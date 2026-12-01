# Setting up Atuin

## Why build from source

The [Quickstart](https://docs.atuin.sh/latest/#quickstart) is a one-line installer:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://setup.atuin.sh | sh
```

That suits end users, but it hides the components. Building from source ([Manual Installation](https://docs.atuin.sh/latest/guide/installation/#manual-installation), Source tab) shows what each part does, and the integration may only need some of them.

## Building

```bash
make atuin
```

This runs, from inside `vendor/atuin`:

```bash
cargo install --path crates/atuin --locked --root $(CURDIR)/.venv
```

* Running inside the submodule lets rustup use the toolchain pinned in Atuin's `rust-toolchain.toml`.
* `--locked` uses the exact dependency versions in `Cargo.lock`.
* `--root` installs into `.venv/bin` instead of `~/.cargo/bin`, so `atuin` is on `PATH` whenever the venv is active. It is absolute because the recipe first `cd`s into `vendor/atuin`.
* To list or remove the install: `cargo install --list --root .venv`, `cargo uninstall atuin --root .venv`.

The VS Code launch configs use a separate debug build: `cd vendor/atuin && cargo build -p atuin`.

## Two trial shells

Both leave `~/.bashrc` and `~/.atuin` alone: `ATUIN_HOME` points Atuin at a folder in the repo. `exit` returns to your normal shell.

| | `make atuin-trial` | `make atuin-output` |
| --- | --- | --- |
| Records | commands only | commands and their output |
| Data in | `.atuin-trial/` | `.atuin-output/` |
| Runs | bash with Atuin's hooks | the daemon, then pty-proxy around bash with Atuin's hooks |

To start over, delete the folder (`rm -rf .atuin-trial`).

Both shells load [scripts/atuin-trial.bashrc](../../scripts/atuin-trial.bashrc), which activates the venv and runs `eval "$(atuin init bash)"`. That line:

* exports a per-shell `ATUIN_SESSION`,
* hooks every command: `atuin history start` before it, `atuin history end` after it,
* binds Ctrl-R and Up to Atuin's search.

## What output capture needs

All three pieces must be running:

1. **The daemon**, which stores the output. It must be up before pty-proxy starts.
2. **pty-proxy**, which runs the shell inside a virtual terminal and reads what it prints.
3. **Atuin's hooks** in the shell that pty-proxy starts. A plain `atuin pty-proxy` starts bash with only `~/.bashrc`, so nothing is captured (`echo $ATUIN_SESSION` is empty there). The Makefile hands pty-proxy the rcfile above.

Settings are passed as environment variables, `ATUIN_<SECTION>__<KEY>`. For example, `ATUIN_OUTPUT__ENABLED=true` is `[output] enabled = true` in the config file. The Makefile sets them, and the shell inherits them. Outside the Makefile, `atuin config enable output-capture` turns on `[daemon]`, `[pty_proxy]` and `[output]` in the config file instead.

To check it works: run `echo capture-test-123` in the capture shell, then `atuin output search capture` (see [reading-data.md](reading-data.md) for the environment it needs).

The daemon keeps running after you exit. Stop it with `ATUIN_HOME=$PWD/.atuin-output .venv/bin/atuin daemon stop`.
