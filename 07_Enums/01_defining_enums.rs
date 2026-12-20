// Chapter 6.1: Defining an Enum, Variants with Data, Methods on Enums, and Option<T>
// Simple School System example.

// 1. Simple enum with unit variants
#[derive(Debug)]
enum GradeLevel {
    Primary,
    Middle,
    High,
}

// 2. Enum where each variant stores different types/amounts of data
enum SchoolNotice {
    Holiday,                                  // No data
    ExamAlert(String),                        // Tuple variant
    ParentMeeting { room: u16, time: String }, // Struct-like variant
}

// 3. Defining methods on an enum using `impl`
impl SchoolNotice {
    fn display(&self) {
        match self {
            SchoolNotice::Holiday => println!("Notice: School is closed today (Holiday)."),
            SchoolNotice::ExamAlert(subject) => {
                println!("Notice: Upcoming exam in {subject}!");
            }
            SchoolNotice::ParentMeeting { room, time } => {
                println!("Notice: Parent meeting in Room {room} at {time}.");
            }
        }
    }
}

// 4. Using `Option<T>` instead of `null`
// Returns `Some(percent)` if eligible for a scholarship, or `None` otherwise.
fn find_scholarship(marks: u32) -> Option<u32> {
    if marks >= 90 {
        Some(50)
    } else if marks >= 80 {
        Some(25)
    } else {
        None
    }
}

fn main() {
    // Creating basic enum values using `::`
    let levels = [GradeLevel::Primary, GradeLevel::Middle, GradeLevel::High];
    println!("School grade levels: {:?}", levels);

    // Creating enum values with attached data
    let notice1 = SchoolNotice::Holiday;
    let notice2 = SchoolNotice::ExamAlert(String::from("Mathematics"));
    let notice3 = SchoolNotice::ParentMeeting {
        room: 204,
        time: String::from("10:30 AM"),
    };

    println!("\n--- School Notices ---");
    notice1.display();
    notice2.display();
    notice3.display();

    // Handling `Option<u32>` safely with `match`
    println!("\n--- Scholarship Check ---");
    for score in [92, 83, 65] {
        match find_scholarship(score) {
            Some(percent) => println!("Marks {score}: {percent}% scholarship awarded!"),
            None => println!("Marks {score}: No scholarship."),
        }
    }
}
