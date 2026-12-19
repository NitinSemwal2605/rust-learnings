// Chapter 5.1: Defining and Instantiating Structs
// Simple examples following the official Rust Book.

// 1. Classic struct with named fields
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

// 2. Tuple structs (named tuples with distinct types)
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// 3. Unit-like struct (no fields)
struct AlwaysEqual;

// Function returning a struct using Field Init Shorthand
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // Shorthand for `username: username`
        email,    // Shorthand for `email: email`
        sign_in_count: 1,
    }
}

fn main() {
    // Creating a mutable struct instance (`mut` lets us change fields)
    let mut user1 = build_user(
        String::from("someone@example.com"),
        String::from("someusername123"),
    );

    // Changing a field using dot notation
    user1.email = String::from("anotheremail@example.com");
    println!(
        "User 1: {} ({}), active: {}, sign-ins: {}",
        user1.username, user1.email, user1.active, user1.sign_in_count
    );

    // Struct update syntax (`..user1`): copies remaining fields from `user1`
    // Note: `username` (a `String`) is moved from `user1` into `user2`!
    let user2 = User {
        email: String::from("user2@example.com"),
        ..user1
    };
    println!(
        "User 2: {} ({}), active: {}, sign-ins: {}",
        user2.username, user2.email, user2.active, user2.sign_in_count
    );

    // Using tuple structs (accessed with `.0`, `.1`, `.2`)
    let black = Color(0, 0, 0);
    let origin = Point(10, 20, 30);
    println!("Color: ({}, {}, {})", black.0, black.1, black.2);
    println!("Point: ({}, {}, {})", origin.0, origin.1, origin.2);

    // Using a unit-like struct
    let _subject = AlwaysEqual;
}
