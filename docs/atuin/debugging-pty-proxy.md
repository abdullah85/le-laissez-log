# Debugging pty-proxy

How to step through `atuin pty-proxy` in VS Code with the **"atuin pty-proxy (debug build, .atuin-output)"** launch config. pty-proxy sits between the terminal and bash: it passes every byte through unchanged, and on the side it renders the output in a vt100 screen so it can cut out each command's output and send it to the daemon. See [how-it-works.md](how-it-works.md) for the overview.

> Source links open the `vendor/atuin` submodule, so they work in VS Code only. On GitHub, browse the same code at the pinned commit [`ad5bf5c`](https://github.com/atuinsh/atuin/tree/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e). See [Source links](README.md#source-links).

The config runs the debug build as `atuin pty-proxy --shell /bin/bash --shell --rcfile --shell scripts/atuin-trial.bashrc`. Each `--shell` adds one word to the shell's command line, so bash starts with `--rcfile scripts/atuin-trial.bashrc`.

## Before you launch

1. **Start "atuin daemon (debug build, .atuin-output)" first.** pty-proxy connects to the daemon once, at startup. Without one, capture is off until pty-proxy restarts (startup step 5).
2. **Build both copies of Atuin from the same commit.** pty-proxy is the debug build, but the rcfile activates `.venv`, so the bash hooks inside run the release build from `make atuin`. The daemon only answers clients of its own build. With a mismatch, `history start` quietly saves to SQLite instead. To check: `strings <binary> | grep -m1 -E '\+[0-9a-f]{40}'` on both binaries should print the same version and commit.
3. **Keep `"terminal": "integrated"`.** pty-proxy reads the terminal size and switches it to raw mode, so it needs a real terminal.

## Two threads, one freeze

pty-proxy runs two threads:

* **main**: forwards your keystrokes to bash and bash's output to the terminal. It also runs the task that sends captures to the daemon.
* **`atuin-pty-emulator`**: renders the output and does the capture (everything in `capture.rs`).

lldb stops every thread at a breakpoint, so the terminal freezes: nothing you type is echoed, and output stops. What you type is kept and arrives once you continue (F5).

## Tracing startup

Break on step 1, or on whichever steps you care about, then F5.

| # | Where | What happens |
| --- | --- | --- |
| 1 | [command/mod.rs:79](../../vendor/atuin/crates/atuin/src/command/mod.rs#L79) | `pty-proxy` takes its own path, not the client one, so no settings are loaded yet |
| 2 | [pty_proxy.rs:87](../../vendor/atuin/crates/atuin-pty-proxy/src/pty_proxy.rs#L87) | no subcommand (such as `init`), so the proxy itself runs |
| 3 | [runtime.rs:109](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L109) | reads the terminal size and opens a new PTY of that size for bash |
| 4 | [runtime.rs:121](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L121) | creates the socket `$TMPDIR/atuin-<uid>/pty-proxy-<dev>-<rdev>.sock`, which tells bash it runs under a proxy (step 9) |
| 5 | [command/mod.rs:117](../../vendor/atuin/crates/atuin/src/command/mod.rs#L117) | sets up capture: loads the settings from `ATUIN_HOME` ([125](../../vendor/atuin/crates/atuin/src/command/mod.rs#L125)) and starts the task that sends captures on. That task connects to the daemon once ([134](../../vendor/atuin/crates/atuin/src/command/mod.rs#L134)). If no daemon is running, it quits without a word |
| 6 | [screen.rs:157](../../vendor/atuin/crates/atuin-pty-proxy/src/screen.rs#L157) | starts the `atuin-pty-emulator` thread |
| 7 | [runtime.rs:166](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L166) | sets `ATUIN_PTY_PROXY_ACTIVE=2` and `ATUIN_PTY_PROXY_SOCKET` for bash. If step 4 failed, it sets `ATUIN_PTY_PROXY_FAILED=1` instead |
| 8 | [runtime.rs:177](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L177) | starts bash in the PTY, then puts the terminal in raw mode ([205](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L205)) |
| 9 | [atuin.bash:11](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L11) | *bash:* `atuin __internal pty-proxy-active` finds the socket and answers `1`, so `__atuin_pty_proxy_owns_tty=1`. From now on the hooks print the markers |

## Tracing one command

Type a command such as `echo hi` in the debug terminal.

| # | Where | What happens |
| --- | --- | --- |
| 1 | [atuin.bash:42](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L42) | *bash:* the preexec hook runs `history start`, then prints `OSC 18188735;C;<id>`. See [debugging-bash-hooks.md](debugging-bash-hooks.md) |
| 2 | [runtime.rs:219](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L219) | *main:* reads a chunk of bash's output and finds the markers in it ([parser.rs:193](../../vendor/atuin/crates/atuin-pty-proxy/src/parser.rs#L193)). The chunk goes to the terminal unchanged ([221](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L221)), then to the emulator ([231](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L231)) |
| 3 | [screen.rs:106](../../vendor/atuin/crates/atuin-pty-proxy/src/screen.rs#L106) | *emulator:* passes the chunk to the capture ([capture.rs:84](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L84)) |
| 4 | [capture.rs:140](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L140) | *emulator:* on `C`, clears its own screen (not yours) and remembers the ID |
| 5 | [capture.rs:153](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L153) | *emulator:* on `D`, ends the capture. An ID that doesn't match the `C` one throws the output away ([162](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L162)) |
| 6 | [capture.rs:218](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L218) | *emulator:* takes the rendered text, including lines that scrolled off, trims blank lines and hands it on ([command/mod.rs:192](../../vendor/atuin/crates/atuin/src/command/mod.rs#L192)). If 128 captures are already waiting, this one is dropped |
| 7 | [command/mod.rs:146](../../vendor/atuin/crates/atuin/src/command/mod.rs#L146) | *main:* redacts secrets. Output that takes too long to redact is dropped |
| 8 | [command/mod.rs:177](../../vendor/atuin/crates/atuin/src/command/mod.rs#L177) | *main:* sends the capture to the daemon |
| 9 | [history_journal.rs:677](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L677) | *daemon process:* finds the command in memory, or else in `history.db`, so output is kept even when `history start` fell back to SQLite. An unknown ID is refused ([706](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L706)) |
| 10 | [history_journal.rs:712](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L712) | *daemon process:* keeps nothing if capture is off, or if the command may print secrets, matches the output filter or names a sensitive file ([717](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L717)). Otherwise it stores the output ([724](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L724)) |

To check: `ATUIN_HOME=$PWD/.atuin-output .venv/bin/atuin output search hi`, or see [reading-data.md](reading-data.md).

Watch these:

* `history_id` in `start_capture` and `end_capture`, and `current_id` against it in `end_capture`
* `contents.start` and `contents.end` before step 6: the text that will be stored
* `output_observed_bytes`: how many bytes the command printed
* `command` at step 10 in the daemon: what the filters are checked against

## Gotchas

* **Every drop is silent.** pty-proxy only logs drops at debug level, and the daemon doesn't treat a filtered command as an error. When output goes missing, break on steps 5 to 10 in turn to find where it stops.
* **No daemon at startup means no capture** for the whole session (startup step 5). Start the daemon, then restart pty-proxy.
* **Pausing in the daemon** for more than 2 seconds while bash runs `history start` makes it save the row twice. See the gotchas in [debugging-history-start.md](debugging-history-start.md#gotchas).
* **To see the markers**, add `"--debug-markers"` to `args`. The markers are then labelled in the terminal.
* **Ending the session**: type `exit` in the debug terminal, and pty-proxy exits with bash's exit code. If you stop the debugger instead, the terminal may stay in raw mode: close it, or run `reset`.
* **Breakpoints in the hooks don't work here**, since bash runs the release build without a debugger. Use the configs in [debugging-bash-hooks.md](debugging-bash-hooks.md) for that.
