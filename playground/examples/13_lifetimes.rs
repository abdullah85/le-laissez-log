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
