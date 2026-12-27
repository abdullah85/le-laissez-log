fn main() {
    let x = 5; // immutable; type inferred as i32
    let mut count = 0; // `mut` allows changes
    count += x;
    let x = "five"; // shadowing: a new `x`, which may have a new type
    let pi: f64 = 3.14; // annotate when inference needs help
    println!("{count} {x} {pi}");
}

// fn main() {
//     println!("Hello, world!");
// }
