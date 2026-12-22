# Debugging `atuin history start`

How to step through `atuin history start` in VS Code with the **"atuin history start (debug build, .atuin-output)"** launch config.

> Source links open the `vendor/atuin` submodule, so they work in VS Code only. On GitHub, browse the same code at the pinned commit [`ad5bf5c`](https://github.com/atuinsh/atuin/tree/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e). See [Source links](README.md#source-links).

`history start` is where a command's history ID is created. Bash runs it just before every command. It builds a row for the command, hands it to the daemon (or else saves it to SQLite), and prints the ID. Everything that comes later uses that ID: `history end`, the output markers, the output store. See [how-it-works.md](how-it-works.md) for the full flow.

Each source link goes to GitHub at commit `ad5bf5c`, which `vendor/atuin` is pinned to. The ↪ next to it opens the same line in the local copy: Ctrl+click it in VS Code. Clicking ↪ in the Markdown Preview also works. By default, each file you open either way replaces the last one in a single preview tab; set `"workbench.editor.enablePreview": false` in your VS Code settings to give each file its own tab.

## What the config imitates

For real, the preexec hook makes this call ([atuin.bash:94](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/shell/atuin.bash#L94) [↪](../../vendor/atuin/crates/atuin/src/shell/atuin.bash#L94)):

```bash
id=$(ATUIN_SHELL=bash atuin history start --hook -- "$1" 2>/dev/null)
```

The launch config makes the same call with the debug build:

| In the hook | In the launch config | Notes |
| --- | --- | --- |
| `atuin` from `.venv/bin` (release) | `vendor/atuin/target/debug/atuin` | the debug build, so lldb has symbols |
| `ATUIN_SHELL=bash` | `"ATUIN_SHELL": "bash"` in `env` | stored as the row's `shell` |
| `--hook` | `"--hook"` in `args` | quiet mode: no warnings, no logs (step 4) |
| `-- "$1"` (the whole command line, one word) | `"--", "${input:atuinCommand}"` | asked for on F5, default `echo debug-hooks-test`, also passed as one word |
| `2>/dev/null` | nothing | `--hook` already throws warnings away |
| `$(…)` keeps the printed ID | the ID appears in the debug terminal | copy it for "atuin history end" |
| `ATUIN_SESSION`, set by `atuin init bash` | not set | each run gets a new session, unless VS Code inherited one (step 9) |
| your shell's settings | `ATUIN_HOME=.atuin-output`, `ATUIN_DAEMON__ENABLED=true` | config and data come from `.atuin-output/`, the daemon is tried first |

## What it produces

One row of the `history` table, still unfinished:

| Field | Value | Set at step |
| --- | --- | --- |
| `id` | a new [UUIDv7](../Bash-learnings.md#atuins-history-ids-are-uuidv7) | 10 (fallback) or 17 (daemon) |
| `timestamp` | now, UTC | 8 |
| `command` | the text you typed in the prompt | 6 |
| `cwd` | `$PWD` | 8 |
| `session` | `ATUIN_SESSION`, or a new UUID | 10 |
| `hostname` | `<host>:<user>` | 10 |
| `author` | your username, unless `ATUIN_HISTORY_AUTHOR` is set | 10 |
| `shell` | `bash` | 8 |
| `exit`, `duration` | `-1`, until `history end` | 9 |

Where the row goes depends on whether a daemon is running:

* **Daemon running:** in the daemon's memory only. Nothing is written to disk until `history end`.
* **No daemon:** straight into `.atuin-output/data/history.db`.

On stdout: the ID, as 32 hex digits with no dashes. Nothing else is printed.

## Before you launch

1. **Build the debug binary:** `cd vendor/atuin && cargo build -p atuin`.
2. **Choose a path.** The config doesn't start a daemon (`daemon.autostart` is off), so:
   * **Fallback path:** make sure no daemon is running on `.atuin-output` (`ATUIN_HOME=$PWD/.atuin-output .venv/bin/atuin daemon stop`). Everything runs in one process.
   * **Daemon path:** run the daemon and the client as two debug sessions, below. The row then crosses to the daemon process, and you can break on both sides. It has to be the debug daemon: the client only uses a daemon of its own build, and with autostart off it quietly falls back to SQLite otherwise (step 14).
3. **Set breakpoints before launching.** The whole run takes milliseconds, so without a breakpoint it finishes before you can pause.

### Running the daemon and the client together

1. Start "atuin daemon (debug build, .atuin-output)" with F5. Leave it running: Call Stack says "Running".
2. While a session runs, the config dropdown and F5 no longer launch anything (F5 means Continue). Press `Ctrl+Shift+P`, run **Debug: Select and Start Debugging**, and pick "atuin history start (debug build, .atuin-output)".
3. Accept the command line it asks for. The client stops at your breakpoint.
4. Call Stack now lists both sessions. Select the `history start` one before F10/F11: the toolbar steps whichever is selected.
5. When the client finishes, its session ends and the daemon keeps running. Repeat from step 2 for another run.

The client waits at most 2 seconds for the daemon (step 13), in real time. If the daemon is paused at a breakpoint while handling the request, the client gives up and falls back to SQLite, so step 18 doesn't return the daemon's ID. To follow the ID back to the client, leave the daemon without breakpoints.

### What it looks like

Two debug sessions, two processes, one VS Code window:

```text
 session "atuin history start"           session "atuin daemon"
 client: one run, then exits             daemon: keeps running
               │                                   │
               └──── gRPC, over a local socket ────┘
                 command, cwd, session, … ─▶
                                  ◀─ history ID
```

Here the client is paused at a breakpoint while the daemon runs. Blue marks the daemon, orange the client, and purple what both share.

![VS Code with the daemon session running and the history start session paused at a breakpoint, with six numbered areas](images/client-and-daemon-sessions.png)

| # | Component | What it shows |
| --- | --- | --- |
| 1 | Daemon session | "Running": it is waiting for a client, and has no stack to show until it pauses |
| 2 | Client session | "Paused On Breakpoint", with its stack. Click a frame to see its code and variables |
| 3 | Debug toolbar | Continue, step, restart and stop, for the session named in the dropdown only |
| 4 | Paused line | The client stopped at `history.rs:50`. See the note on this line below |
| 5 | Variables | The locals of the frame selected in Call Stack |
| 6 | Terminals | One per session: the daemon's logs in one, the client's printed ID (step 23) in the other |

**Switching sessions.** Click a session in Call Stack, or pick it from the toolbar dropdown, which lists the running sessions:

![Toolbar dropdown listing the daemon and history start sessions](images/session-dropdown.png)

With the daemon selected (1), the toolbar acts on the daemon (2): it offers Pause, and the step buttons are greyed out. Variables is empty and Watch says "not available" (3), because the daemon is running. The client stays paused; select it again to go on stepping.

<img src="images/daemon-session-selected.png" width="600" alt="Run and Debug panel with the daemon session selected: Pause in the toolbar, empty Variables, Watch not available">

**Breakpoints are shared by both sessions.** `history.rs:50` is in the definition of the `history start` arguments. clap builds the definitions of all subcommands whenever `atuin` starts, before it parses anything (during step 1), so this breakpoint also stops the daemon as it starts. Press F5 to continue it, or set the breakpoint once the daemon is running. To stop in code that only `history start` runs, break on step 7 or later.

**Errors in Watch are harmless.** Watch expressions are shared by every debug session too. The bash ones above (`BASH_SOURCE`, `ATUIN_HISTORY_ID` and so on) are left over from [debugging the bash hooks](debugging-bash-hooks.md) and mean nothing in Rust. `settings` fails because the selected frame has no such variable.

## Step by step

Break on step 1, or on the first step of whichever phase you care about, then F10 (over) and F11 (into) down the chain. The steps are grouped into five phases.

### 1. From `main` to the history code

| # | Where | What happens |
| --- | --- | --- |
| 1 | [main.rs:55](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/main.rs#L55) [↪](../../vendor/atuin/crates/atuin/src/main.rs#L55) | clap parses `history start --hook -- echo debug-hooks-test` into `Cmd::Start { hook: true, command: ["echo debug-hooks-test"], .. }` ([history.rs:49](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L49) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L49)) |
| 2 | [command/mod.rs:76](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/mod.rs#L76) [↪](../../vendor/atuin/crates/atuin/src/command/mod.rs#L76) | a client command, so it goes to `client::Cmd::run` |
| 3 | [client.rs:249](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L249) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L249) | `run_inner` prepares the command. The tokio runtime is single-threaded ([257](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L257) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L257)) and runs it at [263](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L263) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L263) |
| 4 | [client.rs:285](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L285) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L285) | `--hook` picks `Quiet::Drop` ([462](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L462) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L462)), so warnings go nowhere. No log is set up either ([history.rs:1237](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1237) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1237)) |
| 5 | [client.rs:290](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L290) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L290) | `Settings::new` reads `.atuin-output/config.toml`, then the `ATUIN_*` variables on top. `ATUIN_DAEMON__ENABLED` becomes `daemon.enabled`: `__` separates the levels ([settings.rs:1715](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/settings.rs#L1715) [↪](../../vendor/atuin/crates/atuin-client/src/settings.rs#L1715)) |
| 6 | [client.rs:328](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L328) [↪](../../vendor/atuin/crates/atuin/src/command/client.rs#L328) | `history` is sent straight on, without opening any database, since it runs before every command. Then [history.rs:1113](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1113) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1113) joins the words after `--` into one string. With one word, nothing changes |

Watch: `settings.daemon.enabled` (true), `settings.daemon.autostart` (false), `settings.db_path`.

### 2. Building the row

| # | Where | What happens |
| --- | --- | --- |
| 7 | [history.rs:535](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L535) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L535) | `start_history_entry` calls `make_starting_history`. F11 into it |
| 8 | [history.rs:392](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L392) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L392) | `cwd` from `$PWD` ([utils.rs:105](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-common/src/utils.rs#L105) [↪](../../vendor/atuin/crates/atuin-common/src/utils.rs#L105)). Trailing spaces are trimmed, since `strip_trailing_whitespace` is on by default ([393](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L393) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L393)), and a command with a NUL byte is dropped ([398](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L398) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L398)). The builder sets `timestamp`, `command`, `cwd` and `shell` ([411](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L411) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L411)) |
| 9 | [builder.rs:107](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history/builder.rs#L107) [↪](../../vendor/atuin/crates/atuin-client/src/history/builder.rs#L107) | `.into()` turns the builder into a `History`, with `exit` and `duration` both `-1`, which means "not finished" |
| 10 | [history.rs:447](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L447) [↪](../../vendor/atuin/crates/atuin-client/src/history.rs#L447) | `History::new` fills in `session` from `ATUIN_SESSION`, or else a new UUID, and `author`. Then the ID: `uuid_v7()` ([459](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L459) [↪](../../vendor/atuin/crates/atuin-client/src/history.rs#L459)) |
| 11 | [history.rs:786](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L786) [↪](../../vendor/atuin/crates/atuin-client/src/history.rs#L786) | `should_save` drops a command that is empty, starts with a space, or matches `history_filter`, `cwd_filter` or the secrets filter. Then `start_history_entry` returns at [536](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L536) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L536): nothing is saved or printed |

Watch: `h` after step 10, especially `h.id`, `h.command`, `h.cwd`, `h.session`, `h.exit`, `h.duration`.

### 3a. Saving it: daemon path

| # | Where | What happens |
| --- | --- | --- |
| 12 | [history.rs:542](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L542) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L542) | `daemon.enabled` is true, so the daemon is tried first |
| 13 | [daemon.rs:159](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L159) [↪](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L159) | connect and send, with a 2-second limit on both together ([154](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L154) [↪](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L154), [160](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L160) [↪](../../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L160)) |
| 14 | [service/mod.rs:102](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/service/mod.rs#L102) [↪](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L102) | `ActiveService::ready` looks for a daemon on its socket ([179](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/service/mod.rs#L179) [↪](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L179)) and checks that it is the same build ([105](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/service/mod.rs#L105) [↪](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L105)). With no daemon, or another build, and autostart off, it fails here ([120](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/service/mod.rs#L120) [↪](../../vendor/atuin/crates/atuin-daemon/src/service/mod.rs#L120)). Go to 3b |
| 15 | [client.rs:128](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/client.rs#L128) [↪](../../vendor/atuin/crates/atuin-daemon/src/client.rs#L128) (daemon crate) | builds the gRPC request. **`h.id` is not in it**: only the command, cwd, session, host, timestamp, author, intent, shell and author kind |
| 16 | [grpc/history/mod.rs:58](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L58) [↪](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L58) | *daemon process:* receives the request and rebuilds the `History` ([62](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L62) [↪](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L62), [pb.rs:109](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/pb.rs#L109) [↪](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/pb.rs#L109)). That goes through `History::new` again, so **the daemon makes a new ID** |
| 17 | [history_journal.rs:346](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/history_journal.rs#L346) [↪](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L346) | *daemon process:* `start_cmd` keeps the row in memory under that ID ([361](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/history_journal.rs#L361) [↪](../../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L361)) until `history end`, and replies with the ID ([grpc/history/mod.rs:66](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L66) [↪](../../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L66)) |
| 18 | [history.rs:544](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L544) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L544) | *client:* returns the daemon's ID. The `h` built in phase 2 is dropped |

Watch: `history.id` in `start_cmd`, then `id` at step 18. It differs from the `h.id` you saw at step 10.

### 3b. Saving it: fallback path

| # | Where | What happens |
| --- | --- | --- |
| 19 | [history.rs:546](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L546) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L546) | the daemon error becomes a warning, which step 4 throws away. `e` says why, for example "no daemon is running" |
| 20 | [history.rs:552](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L552) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L552) | opens `.atuin-output/data/history.db` |
| 21 | [history.rs:429](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L429) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L429) | `handle_start` saves the row as it is. A failed save is only logged at debug level ([430](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L430) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L430)), which `--hook` turns off |
| 22 | [history.rs:555](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L555) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L555) | returns `h.id`, the ID from step 10 |

Watch: `e` at step 19, and the `Err` at step 21, if any.

### 4. Printing the ID

| # | Where | What happens |
| --- | --- | --- |
| 23 | [history.rs:1125](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1125) [↪](../../vendor/atuin/crates/atuin/src/command/client/history.rs#L1125) | prints the ID. In bash this becomes `ATUIN_HISTORY_ID`. Here, copy it from the debug terminal |

## Checking the result

* **Fallback path:** the row is on disk, with `exit` and `duration` at -1:

  ```bash
  sqlite3 .atuin-output/data/history.db \
    "select id, command, cwd, session, exit, duration from history order by timestamp desc limit 3"
  ```

* **Daemon path:** the row is not in `history.db` yet. Run "atuin history end (debug build, .atuin-output)" with the ID, then run the query above. See [Tracing history end](debugging-bash-hooks.md#tracing-history-end).

## Gotchas

* **The ID depends on the path.** On the daemon path, the printed ID is made by the daemon (step 16), not the `h.id` you watched in the client (step 10). Compare against the printed one.
* **The fallback is silent.** With `--hook`, nothing tells you the daemon was skipped. Break on step 19, or remove `"--hook"` from `args` to get the warning on stderr.
* **A printed ID doesn't mean a saved row.** On the fallback path, a failed save is ignored (step 21) and the ID is printed anyway.
* **No ID printed** means step 11 dropped the command. Check `h.command` against your filters.
* **Pausing in the daemon for more than 2 seconds** makes the client give up (step 13) and also save the row to SQLite under its own ID (step 22). The daemon still keeps its copy under a different ID, which is never printed and is lost when the daemon stops. Step through the daemon quickly, or break only in the client.
* **Each run is a new session**, since `ATUIN_SESSION` isn't set (step 10). If VS Code was started from a shell with Atuin, it may be inherited instead.
* **`cwd` comes from `$PWD`**, which the debugger inherits from VS Code. It may not be the launch config's `cwd`.
