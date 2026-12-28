fn square(n: i32) -> i32 {
    n * n // no semicolon: this is the return value
}

fn main() {
    let size = if square(4) > 10 { "big" } else { "small" };
    println!("{size}");
}
