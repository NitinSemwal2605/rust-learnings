# Number Guessing Game (`02_NumberGuessing`)

A simple Day-1 Rust CLI game where the player guesses a secret number between `1` and `100` while the program counts how many valid attempts it took.

## How to Run

From inside this directory:

```bash
cargo run
```

*(Or open `src/main.rs` in the IDE and press **`Ctrl+Shift+B`**.)*

## Example Output

```text
Guess the number between 1 and 100!
Enter your guess:
20
Too small!
Enter your guess:
60
Too big!
Enter your guess:
42
You win! You guessed it in 3 attempts.
```

## Concepts Practiced

- Variables and mutability (`let` vs `let mut`)
- Infinite loops (`loop`, `continue`, `break`)
- Reading terminal input (`std::io::stdin().read_line`)
- Parsing strings into integers (`trim().parse()`) and handling errors with `match`
- Conditional branching (`if` / `else if` / `else`)
