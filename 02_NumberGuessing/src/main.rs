use std::io;

fn main() {
    let secret_number = 42; // Secret number to guess.

    let mut attempts = 0; // `mut` means this variable can change.

    println!("Guess the number between 1 and 100!");

    loop {
        println!("Enter your guess:");

        let mut guess = String::new(); // Empty text to hold the user's input.
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read input");

        if guess.is_empty() {
            break; // Exit if input ends.
        }

        // Convert the typed text into a number (u32).
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number.");
                continue; // Skip the rest and ask again.
            }
        };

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
