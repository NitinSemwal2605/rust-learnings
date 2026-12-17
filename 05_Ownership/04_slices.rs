// Topic 4.3: The Slice Type (&str and &[T])
// Real-life analogy: Highlighting a first name / email username without copying, and slicing weekly expenses.

fn main() {
    // --- 1. String Slices (&str) ---
    let full_name = String::from("Nitin Semwal");
    let first_name = extract_first_word(&full_name);
    println!("First name slice: {first_name}");

    // Because `first_name` borrows `full_name`, Rust stops us from clearing `full_name`
    // while `first_name` is still in use:
    // full_name.clear(); // Compile error if `first_name` is used afterwards!
    println!("Welcome, {first_name}! (Full name: {full_name})");

    // --- 2. String Literals Are Slices (&str) + Flexible Parameters ---
    // `extract_username` takes `&str`, so it works with both `&String` and string literals!
    let email_string = String::from("alex@example.com");
    let email_literal = "sam@company.org";
    println!("Username 1: {}", extract_username(&email_string));
    println!("Username 2: {}", extract_username(email_literal));

    // --- 3. Array Slices (&[T]) ---
    // Real-life example: Daily expenses for a week (Mon..Sun), inspecting just the weekend!
    let weekly_expenses = [120, 85, 200, 60, 150, 310, 290];
    let weekend_expenses = &weekly_expenses[5..]; // Saturday & Sunday without copying.
    println!(
        "All expenses: {:?} | Weekend total: {}",
        weekly_expenses,
        total_expenses(weekend_expenses)
    );
}

fn extract_first_word(text: &str) -> &str {
    let bytes = text.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &text[..i];
        }
    }
    text
}

fn extract_username(email: &str) -> &str {
    match email.find('@') {
        Some(idx) => &email[..idx],
        None => email,
    }
}

fn total_expenses(days: &[i32]) -> i32 {
    let mut sum = 0;
    for &amount in days {
        sum += amount;
    }
    sum
}
