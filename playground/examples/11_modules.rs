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
