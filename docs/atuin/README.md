# Atuin

[Atuin](https://github.com/atuinsh/atuin) replaces shell history with a SQLite database. For every command, it records the directory, duration, exit code, session and machine. These pages evaluate it as a source of terminal events for the Collect phase: which parts are needed, and how to read what it records. Sync is ignored, since the goal is local-first.

## Summary so far

* **Commands are easy to read.** Each one is a row in `history.db`, a plain SQLite table that can be queried and listed directly.
* **Output is harder.** Atuin can capture what a command printed (opt-in, since v18.24.5), but only with its daemon and pty-proxy running. The output is stored in an internal binary format and can only be read through Atuin, by search word or by history ID. It comes back as plain text, linked to `history.db` by `id`.
* **Output can be missing** for a command that is in `history.db`: full-screen programs are skipped, and filters drop output without an error.
* **Next step:** try the MCP server's `atuin_output` tool on each `id` from `history.db`, to read all output without needing a search word.

## Pages

Read in this order:

| Page | What it covers |
| --- | --- |
| [setup.md](setup.md) | Building Atuin from source and the two trial shells (`make atuin-trial`, `make atuin-output`) |
| [storage.md](storage.md) | What Atuin stores, where, and its limits |
| [reading-data.md](reading-data.md) | Ready-to-run commands to read history, output and logs |
| [how-it-works.md](how-it-works.md) | How one command is logged and its output captured, with links into the source |
| [debugging-bash-hooks.md](debugging-bash-hooks.md) | Stepping through Atuin's bash hooks and `atuin history` in VS Code |

Related: [Bash-learnings.md](../Bash-learnings.md) explains the bash idioms in Atuin's hooks, and [Launch-configs.md](../Launch-configs.md) lists the VS Code launch configs.

## Source links

Atuin is vendored as a git submodule in `vendor/atuin`, pinned to commit `ad5bf5c`. Links into its code come in pairs: the first goes to GitHub at that commit, and **local** opens the same line in the submodule, e.g. from VS Code.
