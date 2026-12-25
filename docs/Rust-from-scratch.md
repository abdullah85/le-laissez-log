# Rust from scratch

A short, hands-on tour of Rust: each section is one small program to run and change. It takes an afternoon. Afterwards, [Rust-crash-course.md](Rust-crash-course.md) applies the same ideas to Atuin's source.

## 0. Setup

Install Rust with [rustup](https://rustup.rs) if `cargo --version` fails. Then make the playground in `playground/`, at the root of this repository:

```bash
cargo new playground && cd playground   # run from the repository root
cargo run          # builds and runs src/main.rs: prints "Hello, world!"
```

`playground/` is in `.gitignore`, so your experiments stay out of the repository's history. Inside an existing git repository, `cargo new` doesn't start a repository of its own.

For each section, replace `src/main.rs` with the example and `cargo run` it. Keep this repository open in VS Code with the rust-analyzer extension: `.vscode/settings.json` lists `playground/Cargo.toml` in `rust-analyzer.linkedProjects`, so you can hover to see types in the playground as well as in Atuin. Until you've run `cargo new`, rust-analyzer reports that it can't load `playground/Cargo.toml`; that warning is expected and goes away once the playground exists. [Rust-crash-course.md](Rust-crash-course.md#0-cargo) explains what `cargo` does and the files it creates.

When the compiler rejects something, read the whole message: it usually says what to change. `rustc --explain E0382` explains any error code at length.

## 1. Variables and types

```rust
fn main() {
    let x = 5; // immutable; type inferred as i32
    let mut count = 0; // `mut` allows changes
    count += x;
    let x = "five"; // shadowing: a new `x`, which may have a new type
    let pi: f64 = 3.14; // annotate when inference needs help
    println!("{count} {x} {pi}");
}
```

| Type | Holds |
| --- | --- |
| `i32`, `i64`, `u8`, `usize` | signed and unsigned integers; `usize` is for sizes and indexes |
| `f64` | floating point |
| `bool`, `char` | `true`/`false`; one Unicode character, `'a'` |
| `(i32, &str)` | a tuple; read with `t.0`, `t.1` |
| `[i32; 3]` | a fixed-size array |

**Try:** remove `mut` and read the error.

## 2. Functions and expressions

```rust
fn square(n: i32) -> i32 {
    n * n // no semicolon: this is the return value
}

fn main() {
    let size = if square(4) > 10 { "big" } else { "small" };
    println!("{size}");
}
```

Almost everything is an expression with a value, including `if` and blocks `{ … }`. A semicolon turns an expression into a statement, so its value is discarded. `return` exists but is mostly used for leaving early.

**Try:** add a `;` after `n * n` and read the error.

## 3. Control flow

```rust
fn main() {
    for i in 1..=3 {
        println!("{i}"); // 1, 2, 3; `1..3` would stop at 2
    }
    let mut n = 10;
    while n > 3 {
        n -= 3; // 10, 7, 4, 1
    }
    let found = loop {
        n += 1;
        if n % 7 == 0 {
            break n; // `loop` can return a value through `break`
        }
    };
    println!("{found}"); // 7
}
```

## 4. Ownership and borrowing

This is the part of Rust that's new. Every value has one owner and is freed when the owner goes out of scope. Instead of handing the value over, you can lend it:

```rust
fn print_len(s: &String) {
    println!("{}", s.len());
}

fn add_bang(s: &mut String) {
    s.push('!');
}

fn consume(s: String) {
    println!("bye {s}");
}

fn main() {
    let mut s = String::from("hi");
    print_len(&s); // shared borrow: read only
    add_bang(&mut s); // mutable borrow: may change it
    let t = s.clone(); // an independent copy
    consume(s); // move: `s` now belongs to `consume`
    // println!("{s}"); // error[E0382]: borrow of moved value
    println!("{t}");
}
```

The rules:

* Any number of `&T` borrows, **or** exactly one `&mut T`, never both at once.
* A borrow can't outlive the value it borrows.
* Passing or assigning an owned value moves it. Small plain types (`i32`, `bool`, `char`, `f64`) are `Copy`: they are copied instead, so they never move.

**Try:** uncomment the `println!`. Then call `print_len(&s)` while a `let r = &mut s;` is still in use.

## 5. Strings and slices

```rust
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}

fn main() {
    let owned = String::from("hello world");
    let w = first_word(&owned); // &String converts to &str automatically
    let lit = "a literal is already a &str";
    println!("{w} | {}", first_word(lit));

    let nums = [1, 2, 3, 4];
    let middle: &[i32] = &nums[1..3]; // a slice: [2, 3]
    println!("{middle:?}");
}
```

`String` owns growable text; `&str` borrows some text, from a `String` or a literal. In the same way `Vec<T>` owns a list and `&[T]` borrows part of one. Functions take `&str` and `&[T]` so that callers can pass either kind.

## 6. Structs and methods

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y } // a constructor is a plain function
    }

    fn dist(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn shift(&mut self, dx: f64) {
        self.x += dx;
    }
}

fn main() {
    let mut p = Point::new(3.0, 4.0);
    println!("{}", p.dist()); // 5
    p.shift(1.0);
    println!("{p:?}"); // Point { x: 4.0, y: 4.0 }
}
```

`&self` reads, `&mut self` changes, and `self` consumes the value. `#[derive(Debug)]` is what makes `{p:?}` work.

## 7. Enums, `match` and `Option`

```rust
use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Empty,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Empty => 0.0,
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Shape::Rect { w: 2.0, h: 3.0 }, Shape::Empty];
    for s in &shapes {
        println!("{:.2}", area(s));
    }

    let maybe: Option<i32> = "42".parse().ok();
    match maybe {
        Some(n) if n > 40 => println!("big {n}"),
        Some(n) => println!("{n}"),
        None => println!("not a number"),
    }
    if let Some(n) = maybe {
        println!("got {n}");
    }
}
```

Each variant of an enum can carry its own data. `match` must handle every variant, so adding one shows you every place to update. Rust has no null: a value that may be missing is `Option<T>`, `Some(v)` or `None`, and you must check which before using it.

**Try:** add a `Triangle` variant and see what the compiler asks for.

## 8. Errors: `Result` and `?`

```rust
use std::fs;
use std::num::ParseIntError;

fn parse_sum(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for word in text.split_whitespace() {
        total += word.parse::<i32>()?; // on Err, return it from parse_sum now
    }
    Ok(total)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{:?}", parse_sum("1 2 3")); // Ok(6)
    println!("{:?}", parse_sum("1 x")); // Err(ParseIntError { kind: InvalidDigit })
    let text = fs::read_to_string("Cargo.toml")?;
    println!("{} lines", text.lines().count());
    Ok(())
}
```

A function that can fail returns `Result<T, E>`: `Ok(value)` or `Err(error)`. `?` passes errors up to the caller, converting them to the caller's error type if needed. `Box<dyn std::error::Error>` accepts any error, which suits `main`. `.unwrap()` crashes on an error: fine in experiments, avoid it in real code. Real projects often use the `anyhow`/`eyre` crates for applications, and `thiserror` for libraries.

**Try:** change the file name to one that doesn't exist.

## 9. Collections, iterators and closures

```rust
use std::collections::HashMap;

fn main() {
    let words = vec!["apple", "bob", "avocado", "cat"];

    let a_words: Vec<String> = words
        .iter()
        .filter(|w| w.starts_with('a'))
        .map(|w| w.to_uppercase())
        .collect();
    println!("{a_words:?}"); // ["APPLE", "AVOCADO"]

    let mut counts: HashMap<char, usize> = HashMap::new();
    for w in &words {
        let first = w.chars().next().unwrap();
        *counts.entry(first).or_insert(0) += 1;
    }
    println!("{counts:?}");

    let total: usize = words.iter().map(|w| w.len()).sum();
    println!("{total}");
}
```

`|w| …` is a **closure**, an inline function. Iterators are lazy: `filter` and `map` do nothing until something like `collect`, `sum` or a `for` loop consumes them. `collect` builds whatever type you annotate.

## 10. Traits and generics

```rust
trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("this is {}", self.name()) // a default method
    }
}

struct Dog;
struct Cat {
    lives: u8,
}

impl Describe for Dog {
    fn name(&self) -> String {
        "a dog".to_string()
    }
}

impl Describe for Cat {
    fn name(&self) -> String {
        format!("a cat with {} lives", self.lives)
    }
}

fn show(x: &impl Describe) {
    println!("{}", x.describe());
}

fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut max = xs[0];
    for &x in xs {
        if x > max {
            max = x;
        }
    }
    max
}

fn main() {
    show(&Dog);
    show(&Cat { lives: 9 });

    let pets: Vec<Box<dyn Describe>> = vec![Box::new(Dog), Box::new(Cat { lives: 3 })];
    for p in &pets {
        println!("{}", p.name());
    }

    println!("{}", largest(&[3, 9, 2]));
}
```

A **trait** is an interface. `impl Describe` and `<T: PartialOrd + Copy>` accept any type that implements the traits, and the compiler generates a copy of the function for each type used. `dyn Describe` picks the method at run time, which lets one `Vec` hold different types. Standard traits you'll implement or derive: `Debug`, `Clone`, `PartialEq`, `Display`, `Default`, `From`.

## 11. Modules and crates

```rust
mod geometry {
    pub fn double(x: i32) -> i32 {
        helper(x) * 2
    }

    fn helper(x: i32) -> i32 {
        x // private: only code in `geometry` can call it
    }
}

use geometry::double;

fn main() {
    println!("{}", double(21));
}
```

Everything is private unless marked `pub`. In a real project, `mod geometry;` in `main.rs` loads `src/geometry.rs`.

Libraries from [crates.io](https://crates.io) are added with `cargo add`, for example `cargo add serde --features derive`, which updates `Cargo.toml`. [docs.rs](https://docs.rs) has every crate's documentation, and `cargo doc --open` builds docs for your project and its dependencies.

## 12. Tests

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add(2, 2), 4);
    }
}
```

`cargo test` runs every `#[test]` function. `cargo test adds` runs only tests whose name contains `adds`. Tests live in a `tests` module at the bottom of the file they test.

## 13. Lifetimes

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let a = String::from("longer one");
    let result;
    {
        let b = String::from("short");
        result = longer(&a, &b);
        println!("{result}"); // fine: `b` is still alive
    }
    // println!("{result}"); // error[E0597]: `b` does not live long enough
}
```

`'a` names how long a borrow lasts. Here it says "the result borrows from `a` or `b`, so it's only valid while both are". The compiler infers lifetimes in most functions. You write them when a function returns a borrow and has more than one borrowed input, or in a struct that holds a borrow. They never change what the code does at run time.

**Try:** uncomment the last line.

## 14. Sharing between threads

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter); // another owner of the same counter
        handles.push(thread::spawn(move || {
            *c.lock().unwrap() += 1; // one thread at a time
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("{}", *counter.lock().unwrap()); // 4
}
```

`Arc` lets several threads own one value; `Mutex` lets them change it one at a time. `move` gives the closure ownership of `c`. Without these, the program doesn't compile: the compiler rules out data races.

Code that mostly waits on the network or disk uses **async** functions and a runtime such as tokio instead of one thread per task. [Rust-crash-course.md §9](Rust-crash-course.md#9-async-await-and-tokio) shows it in Atuin.

## 15. Put it together

Write `wordcount`, a program that:

1. Takes a file path argument: `cargo run -- notes.txt`. Use `std::env::args()`.
2. Reads the file and counts each word, ignoring case, in a `HashMap<String, usize>`.
3. Prints the 5 most common words, with their counts.
4. Exits with a clear message, not a crash, when the file is missing: return `Result` from `main`.
5. Has a test for the counting function.

Run `cargo fmt` to format the code and `cargo clippy` to get suggestions on making it more idiomatic.

## Next

* [Rust-crash-course.md](Rust-crash-course.md): the same ideas in a real codebase, Atuin.
* [The Rust Book](https://doc.rust-lang.org/book/): the full explanation of each section here.
* [Rustlings](https://github.com/rust-lang/rustlings): small exercises to fix, one concept at a time.
* [Rust by Example](https://doc.rust-lang.org/rust-by-example/) and the [standard library docs](https://doc.rust-lang.org/std/).
