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
