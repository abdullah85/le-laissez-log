# VS Code launch configurations

The [.vscode/launch.json](../.vscode/launch.json) file has one config per process worth stepping through. Pick one in Run and Debug (Ctrl-Shift-D) and press F5. Each config allows you to run a particular part of the capture process as it occurs in actual execution.

## Before you start

| For | Needs |
| --- | --- |
| `aw-*` configs | Python extension (`ms-python.python`) and the venv from `make setup`, selected as the interpreter |
| `atuin …` (lldb) configs | CodeLLDB (`vadimcn.vscode-lldb`) and a debug build: `cd vendor/atuin && cargo build -p atuin` |
| `atuin bash hooks` | Bash Debug (`rogalmic.bash-debug`) and the release build from `make atuin` |

## ActivityWatch

| Config | Runs |
| --- | --- |
| aw-server | `aw-server` on the normal port (5600) and database |
| aw-server (--testing) | `aw-server --testing` on port 5666, the same as `make server` |
| aw-watcher-terminal (--testing) | `aw_watcher_terminal.py --testing`, the same as `make run`; start the testing server first |

## Atuin

All Atuin configs use `ATUIN_HOME=.atuin-output` with the daemon and output capture turned on, so they share data with `make atuin-output` and not with your own `~/.atuin`.

| Config | Runs | Asks for |
| --- | --- | --- |
| atuin daemon | `atuin daemon start --force --show-logs` | |
| atuin pty-proxy | `atuin pty-proxy` around bash with `scripts/atuin-trial.bashrc`; start the daemon first ([walkthrough](atuin/debugging-pty-proxy.md)) | |
| atuin output search | `atuin output search <query>` | query (default `capture`) |
| atuin history start | `atuin history start --hook -- <command>`, as the preexec hook does ([walkthrough](atuin/debugging-history-start.md)) | command (default `echo debug-hooks-test`) |
| atuin history end | `atuin history end --hook --exit 0 -- <id>`, as the precmd hook does ([walkthrough](atuin/debugging-bash-hooks.md#tracing-history-end)) | the ID printed by history start |
| atuin bash hooks | [scripts/debug-atuin-hooks.sh](../scripts/debug-atuin-hooks.sh), which calls the bash hooks around one command | |

### Prompts

The prompts in the "Asks for" column come from the `inputs` section at the bottom of [launch.json](../.vscode/launch.json). An argument such as `${input:atuinCommand}` names an input there; a `promptString` input opens a text box on F5, with its `description` as the prompt and its `default` filled in. The answer replaces the `${input:…}` argument.

| Input | Used by | Default |
| --- | --- | --- |
| `atuinCommand` | history start | `echo debug-hooks-test`, the same as `debug-atuin-hooks.sh`, so rows from both look alike |
| `atuinHistoryId` | history end | none: paste the ID `history start` printed |
| `atuinQuery` | output search | `capture` |

## Typical sessions

* **Command output capture:** start "atuin daemon", then "atuin pty-proxy", and run commands in its terminal. See [atuin/debugging-pty-proxy.md](atuin/debugging-pty-proxy.md) for where to break.
* **One command, step by step:** "atuin bash hooks", then "atuin history start" and "atuin history end". See [atuin/debugging-bash-hooks.md](atuin/debugging-bash-hooks.md) for breakpoints and what to look for.
* **Client and daemon together:** "atuin daemon", then "atuin history start" from **Debug: Select and Start Debugging**. See the [annotated screenshots](atuin/debugging-history-start.md#what-it-looks-like).
* **Watcher to server:** "aw-server (--testing)", then "aw-watcher-terminal (--testing)".
