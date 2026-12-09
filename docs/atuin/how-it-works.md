# How Atuin logs a command and captures its output

One command goes down two paths that share its history `id`: the command line is logged to `history.db`, and its output is captured to the output store. [README.md](README.md#the-parts) introduces the parts involved, and its [glossary](README.md#glossary) explains the terms.

> Source links open the `vendor/atuin` submodule, so they work in VS Code only. On GitHub, browse the same code at the pinned commit [`ad5bf5c`](https://github.com/atuinsh/atuin/tree/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e). See [Source links](README.md#source-links).

```text
bash preexec ─ atuin history start ──gRPC StartHistory──▶ daemon: keep in memory
bash prints OSC C;<id> ─▶ pty-proxy starts capturing
   …command output…  ─▶ pty-proxy renders it in a vt100 screen
bash prints OSC D;<id> ─▶ pty-proxy ──gRPC RegisterCommandOutput──▶ daemon: filter → fjall + FTS5
bash precmd ─ atuin history end ──gRPC EndHistory──▶ daemon: record store → history.db
```

## Logging the command

| # | What happens | Code |
| --- | --- | --- |
| 1 | Before the command runs, `__atuin_preexec` runs `atuin history start` and sets `ATUIN_HISTORY_ID`. | [atuin.bash:94](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L94) |
| 2 | The CLI sends it to the daemon. | [history.rs:543](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L543), [daemon.rs:156](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L156) |
| | If the daemon is down, the CLI writes to SQLite itself. | [history.rs:426](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L426) |
| 3 | The daemon only keeps it in memory. | [grpc/history/mod.rs:58](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L58), [history_journal.rs:346](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L346) |
| 4 | Once the command finishes, `__atuin_precmd` runs `atuin history end` in the background, which reaches `HistoryJournal::finish`. | [atuin.bash:147](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L147), [history_journal.rs:384](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L384) |
| 5 | It writes the record store first, which is the source of truth. | [store.rs:297](../../vendor/atuin/crates/atuin-client/src/history/store.rs#L297) |
| 6 | Then it writes the `history.db` row. If this fails, the row comes back on `atuin store rebuild history`. | [database.rs:433](../../vendor/atuin/crates/atuin-client/src/database.rs#L433) |

## Capturing the output

| # | What happens | Code |
| --- | --- | --- |
| 1 | Bash prints `OSC 18188735;C;<id>` before the output and `…;D;<id>` after it, only when pty-proxy owns the terminal. | [atuin.bash:42](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L42), [:53](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L53) |
| 2 | pty-proxy reads the shell's output, parses the markers and passes the bytes on unchanged. | [runtime.rs:219](../../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L219), [parser.rs:193](../../vendor/atuin/crates/atuin-pty-proxy/src/parser.rs#L193) |
| 3 | A vt100 emulator renders the output. | [screen.rs:110](../../vendor/atuin/crates/atuin-pty-proxy/src/screen.rs#L110) |
| 4 | On `C` the screen is cleared. | [capture.rs:140](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L140) |
| 5 | On `D` it takes the rendered text, including lines that scrolled off, and sends it on. Full-screen programs are skipped, and long output keeps only its start and end. | [capture.rs:153](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L153), [:218](../../vendor/atuin/crates/atuin-pty-proxy/src/capture.rs#L218) |
| 6 | Still in pty-proxy, secrets are redacted and the capture is sent to the daemon. | [command/mod.rs:148](../../vendor/atuin/crates/atuin/src/command/mod.rs#L148), [:177](../../vendor/atuin/crates/atuin/src/command/mod.rs#L177) |
| 7 | The daemon drops the output, without an error, if capture is off, the command may hold secrets, the output matches the output filter, or the command names a sensitive file. | [history_journal.rs:677](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L677) |
| 8 | It writes the output to fjall as MessagePack, and the start and end text to the FTS5 index. A missed index entry is fixed later by the reconciler. | [persistence/mod.rs:53](../../vendor/atuin/crates/atuin-daemon/src/output_capture/persistence/mod.rs#L53), [blob/fjall/mod.rs:57](../../vendor/atuin/crates/atuin-daemon/src/output_capture/persistence/blob/fjall/mod.rs#L57) |

The output usually arrives *before* `history end`, so the daemon matches it to the command it holds in memory, falling back to `history.db`. What this means for the stored output is in [storage.md](storage.md#limits).

## Stepping through it

* **Output capture:** [debugging-pty-proxy.md](debugging-pty-proxy.md).
* **Hooks and `atuin history`:** [debugging-bash-hooks.md](debugging-bash-hooks.md).
