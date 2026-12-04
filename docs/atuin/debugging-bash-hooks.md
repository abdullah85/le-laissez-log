# Debugging Atuin's bash hooks

How to step through the bash side of Atuin, one command at a time, in VS Code. See [how-it-works.md](how-it-works.md) for the rest of the flow (pty-proxy and the daemon).

## What runs

`eval "$(atuin init bash)"` loads `atuin.bash` ([upstream](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash)). Around every command, bash calls two of its functions:

```text
__atuin_preexec "echo …"            before the command
   94  id=$(atuin history start …)  new history ID (row kept by the daemon until the end)
   95  export ATUIN_HISTORY_ID=$id
   96  __atuin_mark_output_start → 42: printf OSC 18188735;C;<id>

eval "echo …"                        the command itself

__atuin_precmd                       after the command
  101  EXIT=$?                       the command's exit code
  146  __atuin_mark_output_end → 53: printf OSC 18188735;D;<id>
  147  (atuin history end --exit … &)  finish the history row, in the background
  148  ATUIN_HISTORY_ID=""
```

Line links: [94](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L94) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L94), [42](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L42) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L42), [101](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L101) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L101), [53](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L53) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L53), [147](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L147) · [local](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L147).

The markers are printed only when pty-proxy owns the terminal (`__atuin_pty_proxy_owns_tty=1`, `ATUIN_PTY_PROXY_ACTIVE=2`). pty-proxy uses them to cut out the command's output.

## Stepping through it

[scripts/debug-atuin-hooks.sh](../../scripts/debug-atuin-hooks.sh) loads `atuin.bash`, pretends pty-proxy owns the terminal, and calls the two hooks by hand around one command (default `echo debug-hooks-test`, or the first argument).

Needs the Bash Debug extension (`rogalmic.bash-debug`).

1. Open `vendor/atuin/crates/atuin/src/shell/atuin.bash` and set breakpoints on lines 94, 96, 101 and 147.
2. Run and Debug (Ctrl-Shift-D) → **"atuin bash hooks (.atuin-output)"** → F5. It stops at the top of the script; F5 again runs to line 94.
3. F10 steps over, F11 steps into (e.g. line 96 into `__atuin_mark_output_start`), F5 runs to the next breakpoint. Hover, or add a Watch for `id`, `ATUIN_HISTORY_ID`, `EXIT` and `cmd` (bare names; `$1` shows the debugger's own arguments, and `cmd` holds the same value).

What to look for:

* After line 94, `id` holds a new ID such as `01a1…`, the same `id` used in `history.db` and the output store.
* The markers print nothing visible; they are escape codes the terminal swallows.
* Line 147 runs in the background (`&`), so stepping over it returns at once.
* If breakpoints in `atuin.bash` stay grey (unverified), press F11 on the `__atuin_preexec` line of the script to step into it.
* F11 on lines 94 and 147 does not enter Atuin: they start a separate `atuin` process (the release build from `.venv/bin`), which bashdb cannot follow. See the next section.

## Stepping into `atuin history start` and `end`

Two lldb launch configs run what lines 94 and 147 run, using the debug build (`cd vendor/atuin && cargo build -p atuin`). Needs the CodeLLDB extension.

* **"atuin history start (debug build, .atuin-output)"** asks for the command line and prints the new history ID.
* **"atuin history end (debug build, .atuin-output)"** asks for that ID and finishes the row with exit 0.

The questions come from the `inputs` section at the bottom of [launch.json](../../.vscode/launch.json). An argument such as `${input:atuinCommand}` names an input there; a `promptString` input opens a text box on F5, with its `description` as the prompt and its `default` filled in. The answer replaces the `${input:…}` argument.

| Input | Used by | Default |
| --- | --- | --- |
| `atuinCommand` | history start | `echo debug-hooks-test`, the same as `debug-atuin-hooks.sh`, so rows from both look alike |
| `atuinHistoryId` | history end | none: paste the ID `history start` printed |
| `atuinQuery` | output search | `capture` |

Set breakpoints before launching, or the run finishes without stopping. In [history.rs](../../vendor/atuin/crates/atuin/src/command/client/history.rs):

* `start_history_entry` ([535](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L535)): F11 into `make_starting_history`, which builds the `History` row.
* `end_history_entry` ([568](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L568)).
* `handle_start` ([426](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L426)) and `handle_end` ([442](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L442)): save to SQLite directly.

Both go to the daemon first and fall back to SQLite when it can't be reached. These configs don't autostart the daemon, so:

1. **Without a daemon**: the daemon call fails, and `handle_start` / `handle_end` run in the same process.
2. **With the daemon**: start "atuin daemon (debug build, .atuin-output)" first, and set breakpoints in its `start_history` and `end_history` ([grpc/history/mod.rs:58](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L58), [72](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L72)). The client now returns early, and the row is saved in the daemon process. Running "atuin bash hooks" also hits these, straight from the bash script.

Until `history end` runs, the row has `duration` and `exit` set to -1.

### Tracing `history start`

What one run of "atuin history start" goes through, top to bottom. Break on the first line, then F11 down the chain, or break on whichever steps you care about.

| # | Where | What happens |
| --- | --- | --- |
| 1 | [main.rs:54](../../vendor/atuin/crates/atuin/src/main.rs#L54) | clap parses `history start --hook -- echo debug-hooks-test` |
| 2 | [client.rs:462](../../vendor/atuin/crates/atuin/src/command/client.rs#L462) | `--hook` picks `Quiet::Drop`: warnings are thrown away, and no log is set up |
| 3 | [client.rs:290](../../vendor/atuin/crates/atuin/src/command/client.rs#L290) | `Settings::new` reads `ATUIN_HOME` and the `ATUIN_*` variables from the launch config |
| 4 | [client.rs:328](../../vendor/atuin/crates/atuin/src/command/client.rs#L328) | `history` is sent straight on, without opening any database (it runs before every command) |
| 5 | [history.rs:1113](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1113) | the words after `--` are joined back into one string |
| 6 | [history.rs:535](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L535) | `make_starting_history` builds the `History` row: new `id`, timestamp, `cwd` from `$PWD` ([392](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L392)), `shell` from `ATUIN_SHELL` |
| 7 | [history.rs:422](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L422) | `should_save` drops a command that is empty, starts with a space, or matches `history_filter`, `cwd_filter` or the secrets filter. Then nothing is saved or printed |
| 8 | [history.rs:543](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L543) | `daemon.enabled` is true, so the daemon is tried first |
| 9 | [daemon.rs:156](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L156) | connects and sends the row, giving up after 2 seconds ([154](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L154)) |
| 10 | [service/mod.rs:102](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L102) | finds the running daemon. With none, and `daemon.autostart` off (the default), it fails here ([120](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L120)) |
| 11 | [grpc/history/mod.rs:58](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L58) | *daemon process:* receives the row and passes it to `start_cmd` ([history_journal.rs:346](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L346)), which keeps it in memory until `history end` |
| 12 | [history.rs:546](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L546) | *no daemon:* the error is turned into a warning, which step 2 throws away |
| 13 | [history.rs:553](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L553) | *no daemon:* `handle_start` writes the row to `.atuin-output/data/history.db` |
| 14 | [history.rs:1125](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1125) | prints the ID, which bash puts in `ATUIN_HISTORY_ID` |

Watch these to tell which way it went: `settings.daemon.enabled` and `settings.daemon.autostart` (step 3 on), `h.command`, `h.cwd` and `h.id` (from step 6), and `e` at step 12, which says why the daemon was skipped.

Gotchas:

* **The fallback is silent.** With `--hook`, nothing tells you the daemon was skipped. Break on step 12, or remove `"--hook"` from the config's `args` to get the warning on stderr.
* **Pausing in the daemon for more than 2 seconds** makes the client give up and save the row to SQLite too (step 13). When the daemon is resumed, it also keeps the row, so the same ID ends up in both places. `history end` then finishes only the daemon's copy, and the SQLite row keeps -1. Step through the daemon quickly, or break only in the client.
* **`cwd` comes from `$PWD`**, which the debugger passes on from VS Code. It may not be the launch config's `cwd`.
* **No ID printed** means step 7 dropped the command. Check `h.command` against your filters.

### Tracing `history end`

What one run of "atuin history end" goes through. Steps 1 to 4 are the same as for `history start` (the same `--hook` quiet mode, settings, and no database opened yet), so this starts after them.

| # | Where | What happens |
| --- | --- | --- |
| 5 | [history.rs:1132](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1132) | clap has already parsed the pasted ID into a `HistoryId` (a bad paste fails before this), `--exit 0`, and no `--duration` |
| 6 | [history.rs:568](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L568) | `daemon.enabled` is true, so the daemon is tried first |
| 7 | [history.rs:516](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L516) | `handle_daemon_end`: a failed command (`exit > 0`) with `store_failed` off is cancelled ([518](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L518)). Otherwise it is ended ([521](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L521)) |
| 8 | [daemon.rs:137](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L137) | only uses a daemon that is already running: no autostart and no timeout. With none, it fails here ([142](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L142)) |
| 9 | [grpc/history/mod.rs:72](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L72) | *daemon process:* with no duration sent, measures it from the row's start timestamp, then calls `finish` |
| 10 | [history_journal.rs:398](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L398) | *daemon process:* looks the ID up in memory. An ID it doesn't hold returns `NotFound`, and the client falls back (step 12) |
| 11 | [history_journal.rs:415](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L415) | *daemon process:* sets `exit` and `duration`, writes the record store first, then `history.db` ([432](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L432)) |
| 12 | [history.rs:572](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L572) | *daemon failed:* the error becomes a warning, which `--hook` throws away |
| 13 | [history.rs:588](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L588) | *daemon failed:* opens `history.db`, the record store and the encryption key, then calls `handle_end` |
| 14 | [history.rs:451](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L451) | loads the row. A missing row (the daemon held it and is gone) is a warning, also thrown away |
| 15 | [history.rs:456](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L456) | a row that already has a duration is left alone, which is what happens when you run end twice |
| 16 | [history.rs:463](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L463) | a failed command with `store_failed` off is deleted |
| 17 | [history.rs:479](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L479) | updates the row in `history.db` and pushes it to the record store ([480](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L480)). Then sync runs, if you're logged in ([482](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L482)) |

Nothing is printed when it works. Check the row with `sqlite3 .atuin-output/data/history.db "select id, command, exit, duration from history order by timestamp desc limit 3"`.

Watch these to tell which way it went: `id`, `exit` and `duration` (from step 5), `e` at step 12, and `h.duration` at step 15.

Gotchas:

* **The daemon must hold the ID.** Use the daemon for both start and end, or for neither. If start fell back to SQLite while end finds a daemon (or the other way round), the daemon says `NotFound` and the client finishes the SQLite row, if there is one. Restarting the daemon between start and end loses the rows it held in memory, so their end finds nothing.
* **Pausing in the daemon blocks the client**, since end has no timeout (unlike start's 2 seconds). Nothing gets saved twice.
* **The duration includes your time.** With no `--duration`, it is measured from when start ran, so it counts the time you spent copying the ID and stepping. Add `"--duration", "1000000"` (nanoseconds) to `args` for a fixed value.
* **The config always passes `--exit 0`.** To follow the failed-command branches (steps 7 and 16), change it to `1` and set `ATUIN_STORE_FAILED=false` in `env`. `store_failed` is on by default.
* **The fallback is silent**, as with start. Break on step 12, or remove `"--hook"` to see the warning.

## Seeing the markers

Run the script without the debugger and make the escape codes visible:

```bash
ATUIN_HOME=$PWD/.atuin-output ATUIN_DAEMON__ENABLED=true ATUIN_DAEMON__AUTOSTART=true ATUIN_OUTPUT__ENABLED=true \
  bash scripts/debug-atuin-hooks.sh | cat -v
```

```text
^[]18188735;C;01a1ed8290c472ef9ab3445fa63b0540^Gdebug-hooks-test
^[]18188735;D;01a1ed8290c472ef9ab3445fa63b0540^G
```

`^[` is ESC and `^G` is BEL. Warnings from `stty` and `bind` are expected, since the script is not an interactive shell.

## Notes

* The bash tricks used in the hooks (`EPOCHREALTIME`, `${var-}`, `declare -p` and others) are explained in [Bash-learnings.md](../Bash-learnings.md).

* Each run adds one row to `.atuin-output/data/history.db` (e.g. `echo debug-hooks-test`, exit 0), but no output: nothing reads the markers without pty-proxy.
* The run autostarts a daemon on `.atuin-output`, which keeps running. To stop it: `ATUIN_HOME=$PWD/.atuin-output .venv/bin/atuin daemon stop`. Wait a second first, so the background `atuin history end` can finish.
