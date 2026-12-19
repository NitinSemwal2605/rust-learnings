// Simple Example Program: Student Record (Structs + impl in action)
// Ties together struct definition, constructor, &self, &mut self, and #[derive(Debug)].

#[derive(Debug)]
struct Student {
    name: String,
    roll_no: u32,
    marks: u32,
}

impl Student {
    // Associated function to create a new Student
    fn new(name: &str, roll_no: u32, marks: u32) -> Self {
        Self {
            name: String::from(name),
            roll_no,
            marks,
        }
    }

    // Immutable method (&self): reads fields without changing them
    fn grade(&self) -> &str {
        if self.marks >= 90 {
            "A"
        } else if self.marks >= 75 {
            "B"
        } else if self.marks >= 50 {
            "C"
        } else {
            "F"
        }
    }

    fn print_report(&self) {
        println!(
            "Roll #{}: {} | Marks: {} | Grade: {}",
            self.roll_no,
            self.name,
            self.marks,
            self.grade()
        );
    }

    // Mutable method (&mut self): updates marks in place
    fn add_bonus_marks(&mut self, bonus: u32) {
        self.marks += bonus;
    }
}

fn main() {
    let mut s1 = Student::new("Aarav", 101, 72);
    let s2 = Student::new("Meera", 102, 91);

    println!("--- Initial Reports ---");
    s1.print_report();
    s2.print_report();

    // Update s1's marks using `&mut self`
    s1.add_bonus_marks(5);

    println!("\n--- After Bonus Marks ---");
    s1.print_report();

    println!("\nDebug view: {:?}", s1);
}
