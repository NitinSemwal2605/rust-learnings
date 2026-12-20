enum Shape {
    Circle { radius: f64 },

    Rectangle { width: f64, height: f64 },
}

// Internal Design for Options in Rust .
/*
enum Option<T> {
    Some(T),
    None,
}
*/

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => 3.14 * radius * radius,

            Shape::Rectangle { width, height } => width * height,
        }
    }
}

fn main() {
    let circle = Shape::Circle { radius: 5.0 };

    let rectangle = Shape::Rectangle {
        width: 10.0,
        height: 20.0,
    };

    println!("Circle area: {}", circle.area());
    println!("Rectangle area: {}", rectangle.area());
}
