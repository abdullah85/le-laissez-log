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
