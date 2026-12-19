# Atuin

[Atuin](https://github.com/atuinsh/atuin) replaces shell history with a SQLite database that records each command's directory, duration, exit code, session and machine. These pages evaluate it as a source of terminal events for the Collect phase. Sync is ignored, since the goal is local-first.

## Summary so far

* **Commands are easy to read.** Each one is a row in `history.db`, a plain SQLite table.
* **Output is harder.** It is captured only when the daemon and pty-proxy run, is stored in an internal format, and can be read only through Atuin, by search word or by history ID.
* **Output can be missing** for a command that is in `history.db`. See the [limits](storage.md#limits).
* **Next step:** try the MCP server's `atuin_output` tool on each `id` from `history.db`, to read all output without needing a search word.

## The parts

```text
 terminal ⇄ pty-proxy ⇄ bash + hooks
               │             │
     output    │             │  command start / end
               ▼             ▼
               └─▶ daemon ◀──┘
                     │
                     ▼
     history.db (commands) + output-capture/ (output)
```

| Part | What it is | What it does |
| --- | --- | --- |
| **Hooks** | bash functions loaded by `eval "$(atuin init bash)"` | Before each command, run `atuin history start`, which returns a new history `id`. After it, run `atuin history end`. In between, print invisible markers carrying the `id` around the output. |
| **pty-proxy** | a process that sits between the terminal and bash | Passes every byte through unchanged. On the side, it renders the output, cuts out each command's part between the markers, and sends it to the daemon. Optional: only needed for output. |
| **daemon** | a background process | Receives both. Holds each command in memory until `history end`, then writes it to the stores. Optional for commands: without it, `atuin history` writes to SQLite itself. |
| **Stores** | files in `$ATUIN_HOME/data/` | `history.db` for commands, `output-capture/` for output, linked by the `id`. |

Everything is tied together by the history `id`, which starts in `history start` and ends up in both stores.

## Glossary

| Term | Meaning |
| --- | --- |
| **history ID** | The `id` of one command, a [UUIDv7](../Bash-learnings.md#atuins-history-ids-are-uuidv7). Shared by `history.db` and the output store. |
| **preexec / precmd** | Hooks that run just before a command and just before the next prompt. Bash has no such hooks of its own; [bash-preexec](https://github.com/rcaloras/bash-preexec), bundled by `atuin init bash`, provides them. Atuin's are `__atuin_preexec` and `__atuin_precmd`. |
| **OSC marker** | An invisible escape code (`ESC ] … BEL`) printed to the terminal. The hooks print `OSC 18188735;C;<id>` before a command's output and `…;D;<id>` after it, and the terminal ignores them. |
| **PTY** | A pseudo-terminal: a pair of file descriptors that looks like a terminal to the program on one end. pty-proxy runs bash in one, so it sees everything bash prints. |
| **vt100 emulator** | Code inside pty-proxy that replays the output on a virtual screen, so what is stored is what the screen showed, not the raw bytes. |
| **gRPC** | How the CLI and pty-proxy talk to the daemon, over a local socket. |
| **record store** | `records.db`: an encrypted copy of each command, used for sync. Atuin treats it as the source of truth and can rebuild `history.db` from it. |
| **fjall** | The key-value store in `output-capture/`, keyed by history ID. |
| **MessagePack** | A compact binary form of JSON. Each fjall value is one. |
| **FTS5** | SQLite's full-text search. The output index uses it to find commands by the words in their output. |
| **`ATUIN_HOME`** | Where Atuin keeps its config, data and logs. The trial shells point it at `.atuin-trial/` or `.atuin-output/`. |
| **`ATUIN_SESSION`** | An ID for one shell, set by `atuin init bash`. Stored as `session` in `history.db`. |

## Pages

### Use it

| Page | What it covers |
| --- | --- |
| [setup.md](setup.md) | Building Atuin and the two trial shells |
| [reading-data.md](reading-data.md) | Ready-to-run commands to read commands, output and logs |

### Understand it

| Page | What it covers |
| --- | --- |
| [storage.md](storage.md) | What each store holds, and the limits on output |
| [how-it-works.md](how-it-works.md) | One command's path through the parts, with links into the source |

### Step through it in VS Code

| Page | What it covers |
| --- | --- |
| [debugging-bash-hooks.md](debugging-bash-hooks.md) | The hooks, and `atuin history end` |
| [debugging-history-start.md](debugging-history-start.md) | `atuin history start`, where each history ID is made |
| [debugging-pty-proxy.md](debugging-pty-proxy.md) | pty-proxy and output capture |
| [Launch-configs.md](../Launch-configs.md) | All the launch configs |

Related: [Bash-learnings.md](../Bash-learnings.md) explains the bash idioms in the hooks. [Rust-crash-course.md](../Rust-crash-course.md) explains enough Rust to read the source.

## Source links

Atuin is a git submodule in `vendor/atuin`, pinned to commit [`ad5bf5c`](https://github.com/atuinsh/atuin/tree/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e). Links such as `history.rs:543` open that line in the submodule, so they work in VS Code but not on GitHub.
