# Rust crash course, for reading Atuin

Enough Rust to follow Atuin's source. It doesn't teach you to write Rust. It follows one command, `atuin history start`, from `main` to the daemon, and explains each Rust feature when the code first uses it. Read [how-it-works.md](atuin/how-it-works.md) first for what that command does. New to Rust? Work through [Rust-from-scratch.md](Rust-from-scratch.md) first.

Each source link goes to GitHub at commit `ad5bf5c`, which `vendor/atuin` is pinned to. The ↪ next to it opens the same line in the local copy: Ctrl+click it in VS Code.

## Reading tips

* **Hover in VS Code.** rust-analyzer shows the type of every variable, and most of Rust's difficulty is not knowing a type. Turn on inlay hints to see types without hovering.
* **F12 (Go to Definition)** works through `use` lines, traits and macros. **Shift+F12** lists callers.
* **Ignore the attributes on a first read.** Lines starting `#[` mostly add logging, lints or generated code. The ones that change behaviour are covered below.
* **Read signatures first.** A function's arguments and return type tell you more than its body: `&Settings` means it only reads settings, `Result<Option<HistoryId>>` means it can fail, and can also succeed with nothing.

## 0. Cargo

`cargo` is Rust's build tool and package manager in one. It reads a project's `Cargo.toml`, downloads its dependencies, calls the compiler (`rustc`) and runs the result. You rarely call `rustc` yourself.

The files cargo works with, as they appear in `vendor/atuin`:

| File | Holds |
| --- | --- |
| `Cargo.toml` | the **manifest**: the package's name and edition, its `[dependencies]` and `[features]`. At the root of a workspace it lists the member crates and the versions they share |
| `Cargo.lock` | the exact version of every dependency, written by cargo. Commit it for programs, so every build uses the same versions; `--locked` makes cargo fail instead of changing it |
| `target/` | everything cargo builds: `target/debug/atuin` from `cargo build`, `target/release/atuin` from `cargo build --release`. Never committed, safe to delete |
| `rust-toolchain.toml` | the Rust version to build with. rustup reads it and installs that version on first use, so `vendor/atuin` builds with its pinned toolchain whatever your default is |
| `~/.cargo/registry` | downloaded crates from [crates.io](https://crates.io), shared by all projects. F12 into a dependency opens its source here |

The root `Cargo.toml` of Atuin is a **workspace** manifest: it has `[workspace]` instead of `[package]`, and builds nothing itself. It names the members (`members = ["crates/*"]`) and pins shared versions in `[workspace.dependencies]`. A member crate opts in with `workspace = true`:

```toml
# vendor/atuin/Cargo.toml
[workspace.dependencies]
atuin-daemon = { path = "crates/atuin-daemon", version = "18.24.5", default-features = false }

# vendor/atuin/crates/atuin/Cargo.toml
[dependencies]
atuin-daemon = { workspace = true, optional = true }
```

`path = …` means the dependency is another crate in this repository, not one from crates.io. `optional = true` means it's only compiled when a feature asks for it (section 1).

The commands this repository uses, all run from `vendor/atuin`:

| Command | Does |
| --- | --- |
| `cargo build -p atuin` | build the debug binary `target/debug/atuin`, which the VS Code launch configs run. `-p` (package) picks one crate of the workspace |
| `cargo run -p atuin -- history list` | build, then run with the arguments after `--` |
| `cargo check` | type-check without producing a binary; the quickest way to see compile errors |
| `cargo test -p atuin-client` | build and run that crate's tests (section 13) |
| `cargo doc --open -p atuin-client` | build HTML docs for a crate and its dependencies |
| `cargo install --path crates/atuin --locked --root <dir>` | build in release mode and copy the binary to `<dir>/bin`. `make atuin` runs this with `.venv` as `<dir>` |
| `cargo tree -p atuin -e features` | show which crates, and which of their features, end up in the build |

The first build compiles every dependency and takes a few minutes. After that cargo only rebuilds what changed. Debug and release builds are kept apart in `target/`, so switching between them doesn't throw either away.

To try cargo on a project of your own, use the playground from [Rust-from-scratch.md](Rust-from-scratch.md#0-setup).

## 1. Crates, modules and `use`

A **crate** is one library or program. Atuin is a **workspace** of crates, all in `crates/` and listed in the root `Cargo.toml` (`members = ["crates/*"]`). The ones on the capture path:

| Crate | Holds |
| --- | --- |
| `atuin` | the `atuin` binary: argument parsing and the `history`, `daemon`, `pty-proxy` commands |
| `atuin-client` | `History`, `HistoryId`, settings, the SQLite database, the record store |
| `atuin-daemon` | the daemon: gRPC services, `HistoryJournal`, output storage |
| `atuin-pty-proxy` | pty-proxy: the PTY, the marker parser, the vt100 screen |
| `atuin-common` | small helpers shared by all of them |

Inside a crate, code is split into **modules**. `mod command;` in [main.rs:14](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/main.rs#L14) [↪](../vendor/atuin/crates/atuin/src/main.rs#L14) means "the module `command` is in `command.rs` or `command/mod.rs`". Then:

| You see | It means |
| --- | --- |
| `use atuin_client::history::History;` | bring `History` from the `atuin-client` crate into scope (dashes become underscores) |
| `use crate::error::CliError;` | from this crate's own `error` module |
| `super::` | the parent module |
| `pub` | visible outside its module; other crates see it only if every module on the path is `pub` too |
| `pub(crate)`, `pub(super)` | visible only in this crate, or the parent module |

**Features** turn code on or off at compile time. `#[cfg(feature = "daemon")]` before an item keeps that item only when the `daemon` feature is on. The defaults are in `[features]` in `crates/atuin/Cargo.toml`, and include `client`, `daemon` and `pty-proxy`. When you see two versions of the same function, one with `#[cfg(not(feature = "…"))]`, only one is compiled.

## 2. `main`, `Result` and `?`

```rust
fn main() -> Result<(), CliError> {
    Ok(Atuin::couture_parse().run()?)
}
```

[main.rs:54](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/main.rs#L54) [↪](../vendor/atuin/crates/atuin/src/main.rs#L54)

`couture_parse()` is `clap`'s `Atuin::parse()` by another name: a method of the `CoutureParser` trait from the `clap-couture` crate, imported at [main.rs:7](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/main.rs#L7) [↪](../vendor/atuin/crates/atuin/src/main.rs#L7). It parses the command line into an `Atuin` struct.

Rust has no exceptions. A function that can fail returns `Result<T, E>`: either `Ok(value)` or `Err(error)`. `()` is the empty type, so `Result<(), CliError>` is "nothing on success, a `CliError` on failure".

`?` after an expression means: if it's `Err`, return that error from this function now; if it's `Ok(v)`, carry on with `v`. Nearly every line in Atuin that can fail ends in `?`. It also converts the error type when needed, through a `From` impl (section 8).

Most Atuin functions return `eyre::Result<T>`, a `Result` whose error type is `eyre::Report`, which accepts any error and keeps a chain of context messages.

## 3. Enums and `match`

The `atuin` command line is parsed into an **enum**: a type that is exactly one of several variants, each with its own data.

```rust
pub enum AtuinCmd {
    #[cfg(feature = "client")]
    #[command(flatten)]
    Client(client::Cmd),
    PtyProxy(atuin_pty_proxy::PtyProxy),
    Uuid,
    // …
}
```

[mod.rs:36](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/mod.rs#L36) [↪](../vendor/atuin/crates/atuin/src/command/mod.rs#L36)

`match` picks the variant and unpacks its data ([mod.rs:74](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/mod.rs#L74) [↪](../vendor/atuin/crates/atuin/src/command/mod.rs#L74)):

```rust
match self {
    Self::Client(client) => client.run(),
    Self::Uuid => { println!("{}", …); Ok(()) }
    // …
}
```

A `match` must cover every variant, or it doesn't compile. `_ =>` matches anything left. `..` inside a pattern skips the remaining fields.

`atuin history start` goes `AtuinCmd::Client` → `client::Cmd::History` ([client.rs:328](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L328) [↪](../vendor/atuin/crates/atuin/src/command/client.rs#L328)) → `history::Cmd::Start`. That last variant has named fields, one per flag ([history.rs:49](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L49) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L49)):

```rust
Start {
    author: Option<String>,
    command: Vec<String>,
    #[arg(long, hide = true)]
    hook: bool,
    // …
},
```

`#[derive(Subcommand)]` on the enum tells the `clap` crate to generate the parser from these fields: `hook: bool` becomes `--hook`, and `command: Vec<String>` takes the words after `--`. The match that runs it is at [history.rs:1101](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1101) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L1101).

## 4. Structs, `impl` and methods

A **struct** is a record with named fields. The row that `history start` builds is a `History` ([history.rs:347](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L347) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L347)):

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    pub id: HistoryId,
    pub timestamp: OffsetDateTime,
    pub duration: i64,
    pub exit: i64,
    pub command: String,
    pub intent: Option<String>,
    // …
}
```

Methods live in a separate `impl History { … }` block. The first argument says how the method uses the value:

| First argument | The method |
| --- | --- |
| `&self` | reads it |
| `&mut self` | changes it |
| `self` | takes it over: the caller can't use it afterwards |
| none | is called on the type, like `History::capture()`: Rust's constructors are ordinary functions, often named `new` |

`Self` means "the type this `impl` is for".

`#[derive(…)]` generates common trait impls (section 7): `Debug` for `{:?}` printing, `Clone` for `.clone()`, `PartialEq` for `==`.

## 5. Ownership and borrowing

The rule behind most of Rust's syntax: every value has one owner, and is freed when its owner goes away. Other code can **borrow** it:

| Type | What you have |
| --- | --- |
| `String`, `Vec<T>`, `History` | the value itself, owned |
| `&str`, `&[T]`, `&History` | a read-only borrow; many can exist at once |
| `&mut History` | a borrow that can change it; only one at a time |

`&str` is a borrowed view of text, often of a `String`. That's why signatures take `command: &str` but structs store `command: String`.

Passing an owned value to a function **moves** it: the caller can't use it again. When both need it, the caller passes a copy with `.clone()`. `start_history_entry` does this ([history.rs:543](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L543) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L543)):

```rust
match handle_daemon_start(settings, h.clone()).await {
    Ok(id) => return Ok(Some(id)),
    Err(e) => { /* log a warning */ }
}
// falls through to the SQLite fallback, which still needs `h`
handle_start(&db, &h).await;
```

`handle_daemon_start` takes `History` by value, because it sends it to the daemon. The fallback below still needs `h`, so a clone goes to the daemon.

`Arc<T>` (section 10) is how several owners share one value.

## 6. `Option`, `Result` and the shortcuts around them

There is no null. A value that may be missing is `Option<T>`: `Some(value)` or `None`. Atuin uses a few shortcuts constantly:

| Code | Meaning | Example |
| --- | --- | --- |
| `let Some(h) = x else { return …; };` | unpack, or leave the function | [history.rs:535](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L535) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L535) |
| `if let Err(e) = x { … }` | run only for that variant | [history.rs:429](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L429) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L429) |
| `cond.then_some(h)` | `Some(h)` if `cond` is true, else `None` | [history.rs:422](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L422) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L422) |
| `x.ok_or_else(\|\| err)?` | turn `None` into an error, then `?` it | [daemon.rs:163](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L163) [↪](../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L163) |
| `x.as_deref()` | `Option<String>` → `Option<&str>`, without giving up the `String` | [history.rs:1119](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1119) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L1119) |
| `x.unwrap_or_default()` | the value, or an empty one | [history.rs:1111](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L1111) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L1111) |
| `x.context("…")?` | add a message to the error, then `?` it | [history.rs:474](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L474) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L474) |
| `x.unwrap()` | the value, or crash; rare outside tests | |

`|args| body` is a **closure**, an inline function. `|| …` takes no arguments.

`??` is two `?` in a row, for a `Result` inside a `Result`. In `daemon::start_history` ([daemon.rs:156](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L156) [↪](../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L156)) the outer one fails if the 2-second timeout ran out, and the inner one if the daemon returned an error:

```rust
let resp = tokio::time::timeout(START_HISTORY_TIMEOUT, start)
    .await
    .wrap_err("timed out waiting for the daemon")??;
```

## 7. Traits

A **trait** is an interface: a set of methods a type promises to have. `impl Trait for Type { … }` keeps the promise.

`HistoryId` wraps a UUID in a struct of its own ([history.rs:218](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L218) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L218)), so a history ID can't be mixed up with any other UUID:

```rust
pub struct HistoryId(uuid::Uuid);   // one unnamed field, read as `self.0`
```

It then implements traits so the rest of Atuin can use it:

| Trait | Gives | Where |
| --- | --- | --- |
| `Display` (derived by the `derive_more` crate; std can't derive it) | `format!("{id}")`, as 32 hex digits: what `history start` prints | [history.rs:217](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L217) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L217) |
| `FromStr` | `"0195…".parse::<HistoryId>()`, used for `atuin history end <id>` | [history.rs:220](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L220) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L220) |
| `Serialize`, `Deserialize` | conversion to and from JSON, MessagePack and others, through `serde` | [history.rs:228](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L228) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L228) |
| `sqlx::Encode`, `Decode` | storing it in a SQLite column | [history.rs:257](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L257) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L257) |

A trait can also describe a role that several types fill. Output storage is written against `BlobStore` ([mod.rs:43](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/output_capture/persistence/blob/mod.rs#L43) [↪](../vendor/atuin/crates/atuin-daemon/src/output_capture/persistence/blob/mod.rs#L43)), and fjall is one implementation of it ([mod.rs:372](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/output_capture/persistence/blob/fjall/mod.rs#L372) [↪](../vendor/atuin/crates/atuin-daemon/src/output_capture/persistence/blob/fjall/mod.rs#L372)). F12 on a trait method jumps to the trait; Ctrl+F12 lists the implementations.

Traits in argument types:

| You see | It means |
| --- | --- |
| `fn f(ids: impl Iterator<Item = HistoryId>)` | any type that implements the trait, chosen at compile time |
| `fn f<T: Trait>(x: T)`, or `where T: Trait` | the same, written as a **generic** |
| `Box<dyn Error + Send + Sync>` | some type that implements `Error`, chosen at run time; `Send + Sync` means it may cross threads |

## 8. `From`, `Into` and builders

`impl From<A> for B` says how to turn an `A` into a `B`. You get the reverse for free: `a.into()` gives a `B` when the type is known. It's also how `?` converts errors: `impl From<eyre::Report> for CliError` ([error.rs:34](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/error.rs#L34) [↪](../vendor/atuin/crates/atuin/src/error.rs#L34)) is what lets `main` use `?` on an `eyre::Result`.

`make_starting_history` builds the row like this ([history.rs:411](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/history.rs#L411) [↪](../vendor/atuin/crates/atuin/src/command/client/history.rs#L411)):

```rust
let h: History = History::capture()
    .timestamp(OffsetDateTime::now_utc())
    .command(command)
    .cwd(cwd.to_string_lossy().into_owned())
    .shell_opt(atuin_common::env::var("ATUIN_SHELL").ok())
    .build()
    .into();
```

1. `History::capture()` ([history.rs:707](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L707) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L707)) starts a **builder** for `HistoryCaptured`, generated by `#[derive(TypedBuilder)]` ([builder.rs:66](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history/builder.rs#L66) [↪](../vendor/atuin/crates/atuin-client/src/history/builder.rs#L66)). A missing required field, here `cwd`, is a compile error.
2. `.build()` returns a `HistoryCaptured`.
3. `.into()` turns it into a `History`, through `impl From<HistoryCaptured> for History` ([builder.rs:86](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history/builder.rs#L86) [↪](../vendor/atuin/crates/atuin-client/src/history/builder.rs#L86)). That's where `exit` and `duration` are set to `-1`.

F12 on `.into()` doesn't help; F12 on the `From` impl does. To find it, search for `impl From<TheSourceType>`.

## 9. `async`, `.await` and tokio

Talking to the daemon or SQLite means waiting. Atuin does this with **async** code:

* An `async fn` doesn't run when called. It returns a **future**, a task waiting to be run.
* `.await` runs a future to its end, letting other tasks run while it waits.
* Something has to drive the futures: the **tokio runtime**. The client builds one and hands it the command's future ([client.rs:254](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client.rs#L254) [↪](../vendor/atuin/crates/atuin/src/command/client.rs#L254)):

```rust
// simplified: `atuin ai` gets new_multi_thread(), every other command this
let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
let res = runtime.block_on(future);
```

From then on, everything under `history.run(…)` is `async fn`, and each call ends in `.await`.

Patterns you'll meet:

| Code | Meaning | Example |
| --- | --- | --- |
| `tokio::time::timeout(d, fut)` | give up after `d`; returns `Result<_, Elapsed>` | [daemon.rs:160](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin/src/command/client/daemon.rs#L160) [↪](../vendor/atuin/crates/atuin/src/command/client/daemon.rs#L160) |
| `tokio::spawn(async move { … })` | start a task running alongside this one; `move` hands it ownership of what it uses | [runtime.rs:208](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-pty-proxy/src/runtime.rs#L208) [↪](../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L208) |
| `tokio::select! { a = x => …, b = y => … }` | wait for whichever finishes first | [runtime.rs:215](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-pty-proxy/src/runtime.rs#L215) [↪](../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L215) |
| `mpsc::channel(64)` | a queue between tasks: `tx.send(m).await` on one side, `rx.recv().await` on the other | [runtime.rs:142](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-pty-proxy/src/runtime.rs#L142) [↪](../vendor/atuin/crates/atuin-pty-proxy/src/runtime.rs#L142) |
| `#[async_trait]`, `#[tonic::async_trait]` | lets a trait have `async fn` methods; ignore it | [mod.rs:53](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L53) [↪](../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L53) |

pty-proxy's output task is a good one to read: it loops forever, and `select!` waits for either new output from bash, or a change of foreground program.

## 10. Shared state in the daemon

The daemon handles many requests at once, on several tasks, and they all use the same `HistoryJournal`. Sharing it needs shared ownership plus a safe way to change it:

| Type | Solves |
| --- | --- |
| `Arc<T>` | several owners of one value. `.clone()` copies the pointer, not the value. Freed when the last owner goes. |
| `Mutex<T>`, `RwLock<T>` | changing it safely: `.lock().await` gives access to one task at a time |
| `DashMap<K, V>` | a `HashMap` that is safe to change from many tasks at once |

The gRPC service holds `journal: Arc<HistoryJournal>` ([mod.rs:36](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L36) [↪](../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L36)). When `history start` reaches the daemon, `start_history` ([mod.rs:58](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/grpc/history/mod.rs#L58) [↪](../vendor/atuin/crates/atuin-daemon/src/grpc/history/mod.rs#L58)) converts the request with `try_into()?` and calls `start_cmd` ([history_journal.rs:346](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/history_journal.rs#L346) [↪](../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L346)), which only does:

```rust
self.active_cmds.insert(id, InFlightCmd { history, span, … });
```

`active_cmds` is a `DashMap<HistoryId, InFlightCmd>` ([history_journal.rs:225](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/history_journal.rs#L225) [↪](../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L225)): the in-memory store from [how-it-works.md](atuin/how-it-works.md#logging-the-command). Note that `start_cmd` takes `&self`, not `&mut self`, and still changes the map. Types like `DashMap` and `Mutex` allow that safely; it's called **interior mutability**.

## 11. Error enums

Libraries in Atuin return their own error enums, so callers can match on what went wrong. `#[derive(thiserror::Error)]` writes the boilerplate, and `#[error("…")]` is the message ([history_journal.rs:259](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-daemon/src/history_journal.rs#L259) [↪](../vendor/atuin/crates/atuin-daemon/src/history_journal.rs#L259)):

```rust
#[derive(Debug, thiserror::Error)]
pub enum CmdFinishError {
    #[error("command {0} is not in flight")]
    NotFound(HistoryId),
    // …
}
```

`{0}` is the variant's first field. The binary mostly uses `eyre` instead, which only cares about the message chain. Rule of thumb: `thiserror` where the caller decides what to do, `eyre` where the error is just reported.

## 12. Macros and attributes you'll see

A name ending in `!` is a **macro**: code that generates code. F12 works on them; rust-analyzer's **Expand macro recursively** command shows what they produce.

| Macro | Does |
| --- | --- |
| `println!`, `format!`, `eprintln!` | print or format; `{x}` inserts `x`, `{x:?}` its `Debug` form |
| `debug!`, `warn!`, `trace!` | log through `tracing`; off unless logging is on |
| `bail!(…)`, `eyre!(…)` | return or make an `eyre` error |
| `fl!("key")` | a translated message, by key |
| `matches!(x, Pattern)` | `true` if `x` matches |
| `vec![…]` | a `Vec` |

| Attribute | Does |
| --- | --- |
| `#[derive(…)]` | generate trait impls |
| `#[cfg(…)]` | compile only if: a feature, the OS, or `test` |
| `#[cfg_attr(cond, attr)]` | apply `attr` only if `cond` holds |
| `#[instrument]` | log entry and exit of the function, through `tracing`; skip it |
| `#[must_use]` | warn if the caller ignores the result |
| `#[allow(…)]`, `#![warn(…)]` | lint settings; skip them |
| `#[test]`, `#[rstest]`, `#[case]` | tests, below |

## 13. Tests

Tests sit at the bottom of the file they test, in a module that is compiled only for `cargo test`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    // …
}
```

`should_save_respects_privacy` ([history.rs:852](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L852) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L852)) is a table of cases, using the `rstest` crate: each `#[case::name(…)]` line runs the test once with those arguments. It's the quickest place to see what `should_save` accepts, for example that a command starting with a space isn't saved.

Run one test, by crate and name:

```bash
cd vendor/atuin && cargo test -p atuin-client should_save_respects_privacy
```

The first run compiles every dependency and takes a few minutes; later runs take seconds.

Tests are also a good way into a function: set a breakpoint in one, and debug it from the **Debug** link rust-analyzer shows above each `#[test]`.

## 14. Lifetimes, briefly

`'a`, `'de` and `'_` are **lifetimes**: names for how long a borrow lasts, so the compiler can check it never outlives the value. In `impl<'de> Deserialize<'de> for HistoryId` ([history.rs:237](https://github.com/atuinsh/atuin/blob/ad5bf5c35b7788c05b8d936f5da59c9ab1ac320e/crates/atuin-client/src/history.rs#L237) [↪](../vendor/atuin/crates/atuin-client/src/history.rs#L237)) it means "the input may be borrowed while deserializing". When reading, you can ignore them: they never change what the code does.

## Further reading

* [Rust-from-scratch.md](Rust-from-scratch.md): runnable lessons covering the language from the start.
* [The Rust Book](https://doc.rust-lang.org/book/), chapters 4 (ownership), 6 (enums), 9 (errors) and 10 (traits).
* [Rust by Example](https://doc.rust-lang.org/rust-by-example/), for short runnable snippets.
* [Async Book](https://rust-lang.github.io/async-book/) and the [tokio tutorial](https://tokio.rs/tokio/tutorial), for section 9.
* `cargo doc --open -p atuin-client` in `vendor/atuin` builds browsable docs for a crate and everything it uses.
