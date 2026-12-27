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
