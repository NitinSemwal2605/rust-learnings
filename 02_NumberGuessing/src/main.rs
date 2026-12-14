use rand::RngExt;
use std::io;

fn main() {
    // Generate a random secret number between 1 and 100.
    let secret_number = rand::rng().random_range(1..=100);

    let mut attempts = 0; // `mut` means this variable can change.

    println!("Guess the number between 1 and 100!");

    loop {
        println!("Enter your guess:");

        let mut guess = String::new(); // Empty text to hold the user's input.
        io::stdin() // Reading input from the user.
            .read_line(&mut guess) // Adding the input to the guess variable.
            .expect("Failed to read input"); // Checking the result of the read operation.

        if guess.is_empty() {
            break; // Exit if input ends.
        }

        // Convert the typed text into a number (u32).
        let guess: u32 = guess.trim().parse().expect("Please enter a valid number.");

        attempts += 1;

        if guess < secret_number {
            println!("Too small!");
        } else if guess > secret_number {
            println!("Too big!");
        } else {
            println!("You win! You guessed it in {attempts} attempts.");
            break;
        }
    }
}
