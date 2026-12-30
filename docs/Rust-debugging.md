# Debugging Rust in VS Code

What happens when you click **Debug** above `fn main()`, and a short session to try it on [04_ownership.rs](../playground/examples/04_ownership.rs). For the F5 configs that debug Atuin itself, see [Launch-configs.md](Launch-configs.md).

Needs the rust-analyzer (`rust-lang.rust-analyzer`) and CodeLLDB (`vadimcn.vscode-lldb`) extensions.

## The components

VS Code is mostly the UI. Separate tools do the work:

```
rust-analyzer ── shows "Run | Debug", asks cargo to build the example
      │
cargo → rustc ── produces target/debug/examples/04_ownership + debug info
      │
VS Code debug UI ◄── Debug Adapter Protocol ──► CodeLLDB ──► LLDB ──► your process
(panels, buttons)       (JSON messages)         (adapter)  (debugger)
```

| Component | Role |
| --- | --- |
| rust-analyzer | Understands the code. Draws the `Run \| Debug` links and the grey hints (`: String`, `ch:`), which are not in the file. Covers the playground because `playground/Cargo.toml` is in `rust-analyzer.linkedProjects` in [settings.json](../.vscode/settings.json) |
| cargo and rustc | Build the program. A debug build includes debug info (DWARF), which maps machine code to source lines and memory to variable names |
| CodeLLDB | Translates between VS Code and LLDB |
| LLDB | The debugger. Pauses the process, reads its memory and steps through it, using `ptrace` on Linux |
| Rust formatters | Scripts shipped with the Rust toolchain. They make LLDB show `s = "hi"` instead of a raw pointer, capacity and length |

## Try it

Set a breakpoint on line 14 of `04_ownership.rs`, the first line of `main`, and click **Debug**. The highlighted line is the one about to run.

1. **Step Over (F10) to line 15.** `s = "hi"` appears under Variables.
2. **Step Into (F11).** The Call Stack gains a `print_len` frame, whose `s` is a reference to `main`'s `s`. The frames below `main` are Rust's runtime, which calls it.
3. **Step Out (Shift-F11), then Step Over until line 17.** `s` is now `"hi!"`: `add_bang` changed it through the mutable borrow.
4. **Step Over line 17.** `s` and `t` have the same text. Expand each one's `[raw]` entry down to the pointer: the addresses differ, because `clone` made a separate copy.
5. **Step Over line 18.** `consume` took `s` and freed its text, but the debugger still lists `s`, now probably as garbage. A move is a rule the compiler enforces; it doesn't erase the old bytes on the stack.

## Things that look wrong but aren't

* **Errors under Watch:** watch expressions are kept between sessions, so ones from another program, such as `BASH_SOURCE` from the [bash hooks](atuin/debugging-bash-hooks.md), can't be evaluated here.
* **Grey, hollow breakpoints:** they belong to code that isn't in this program.
* **"Breakpoint at … could not be resolved, but a valid location was found at …":** a breakpoint left in another project matched a file with a similar name, such as a `mod.rs` in Rust's standard library. If the program stops somewhere strange, untick that breakpoint.
* **The config name in the status bar:** that is what F5 would start from [launch.json](../.vscode/launch.json). The **Debug** link ignores it, so use the link for playground examples.
