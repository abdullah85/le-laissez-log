# What Atuin stores

Everything lives in `$ATUIN_HOME/data/` (`.atuin-trial/data/` or `.atuin-output/data/`, see [setup.md](setup.md)). The stores are linked by the history entry's `id`, a [UUIDv7](../Bash-learnings.md#atuins-history-ids-are-uuidv7).

> Source links open the `vendor/atuin` submodule, so they work in VS Code only. On GitHub, browse the same code at the pinned commit [`ad5bf5c`](https://github.com/atuinsh/atuin/tree/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e). See [Source links](README.md#source-links).

| File | Holds | Readable? |
| --- | --- | --- |
| `history.db` | one row per command | yes, plain SQLite |
| `output-capture/` | each command's output | only through Atuin |
| `output-capture-index-2.sqlite` | search index for the output | words only, not the text |
| `records.db`, `meta.db`, `key`, `kv.db`, `scripts.db`, `threads.db` | the record store (an encrypted copy of each command, for sync), settings, AI and other features | not needed for Collect |

## Commands: `history.db`

The `history` table has one row per command:

| Column | Meaning |
| --- | --- |
| `id` | history ID, shared with the output store |
| `command` | the command line |
| `exit` | exit code |
| `duration` | run time in nanoseconds |
| `timestamp` | start time in nanoseconds since 1970 |
| `cwd` | directory it ran in |
| `session` | the shell it ran in (`ATUIN_SESSION`) |
| `hostname` | the machine |

To inspect the schema: `sqlite3 -readonly .atuin-trial/data/history.db`, then `PRAGMA table_info(history);`. Atuin's search (Up / Ctrl-R) and `atuin stats` both read this table.

## Output: `output-capture/`

Only written when output capture is on (`make atuin-output`). Atuin's docs ([output-capture.md](../../vendor/atuin/docs/docs/guide/output-capture.md)) say only that it is keyed by history ID and must not be edited. The source shows more:

* It is a [fjall](https://github.com/fjall-rs/fjall) key-value store. Each value is MessagePack: `{output_start, output_end, output_observed_bytes, terminal_width, terminal_height}` ([schema/v2.rs](../../vendor/atuin/crates/atuin-daemon/src/output_capture/persistence/blob/fjall/schema/v2.rs)).
* The format is internal and versioned (`output_capture_v2`), so it may change. Read it through Atuin, not from disk.

`output-capture-index-2.sqlite` is an FTS5 index. It is contentless: it holds the searchable words, not the text.

## Limits

Why output can be missing or differ from what the command printed:

* What is stored is what the screen showed, not the raw bytes. A progress bar is saved as its last frame.
* Full-screen programs such as `vim` and `less` are skipped. The output of `… | less` is not stored, and its `duration` includes the time `less` was open.
* Output over 1 MB keeps only its start and end.
* Recognised secrets are replaced with `****`, and some commands are dropped entirely (see [how-it-works.md](how-it-works.md#capturing-the-output)).
* Old output is removed once a disk limit is reached.
* Output is a snapshot. A relative time such as `1m ago` inside it never updates; use `history.db`'s `timestamp`.
* Captured output stays local and is never synced.
