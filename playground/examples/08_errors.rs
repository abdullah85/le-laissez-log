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
