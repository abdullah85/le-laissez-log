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
