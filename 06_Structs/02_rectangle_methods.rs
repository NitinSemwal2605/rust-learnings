// Chapter 5.2 & 5.3: Debug Printing, Methods, and Associated Functions
// Simple Rectangle example following the official Rust Book.

// `#[derive(Debug)]` lets us print the struct with `{:?}`, `{:#?}`, and `dbg!`.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// First `impl` block: methods and associated functions for `Rectangle`
impl Rectangle {
    // An associated function is a function that belongs to a struct but does not take self as a parameter.
    // Associated function (constructor) — no `self`, called with `Rectangle::square(5)`
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    // `&self` borrows the Rectangle immutably (read-only)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Method with the same name as a field (`width`)
    fn has_width(&self) -> bool {
        self.width > 0
    }

    // Method taking another `&Rectangle` as a parameter
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    // `&mut self` borrows the Rectangle mutably so we can change its fields
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}

// Second `impl` block (Rust allows multiple `impl` blocks for the same struct)
impl Rectangle {
    fn describe(&self) {
        println!(
            "Rectangle {}x{} -> area = {}",
            self.width,
            self.height,
            self.area()
        );
    }
}

fn main() {
    let mut rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let sq = Rectangle::square(25);

    // Debug printing
    println!("rect1 (compact): {:?}", rect1);
    println!("rect1 (pretty): {:#?}", rect1);
    dbg!(&rect2);

    // Calling methods
    println!("Has non-zero width? {}", rect1.has_width());
    rect1.describe();
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold sq? {}", rect1.can_hold(&sq));

    // Mutating using `&mut self`
    rect1.scale(2);
    print!("After scaling x2: ");
    rect1.describe();
}
