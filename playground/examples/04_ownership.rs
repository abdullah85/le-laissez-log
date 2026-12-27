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
