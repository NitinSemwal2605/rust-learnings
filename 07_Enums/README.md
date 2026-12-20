# Chapter 6: Enums and Pattern Matching

Detailed notes and simple runnable examples based on *The Rust Programming Language* — [Chapter 6: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html).

---

## 6.1 Defining an Enum

An **enum** (enumeration) lets you define a type by listing all of its possible **variants**. Unlike a struct (which groups fields that *all* exist together), an enum value can only be **one** of its variants at a time.

```rust
enum GradeLevel {
    Primary,
    Middle,
    High,
}

let level = GradeLevel::High;
```

### Enum Variants Can Hold Data
Each variant can attach different types and amounts of data directly—no extra structs needed:

```rust
enum SchoolNotice {
    Holiday,                              // Unit-like variant (no data)
    ExamAlert(String),                    // Tuple variant (1 String)
    ParentMeeting { room: u16, time: String }, // Struct-like variant (named fields)
}
```

### Methods on Enums (`impl`)
Just like structs, you can define methods and associated functions on enums using `impl`:

```rust
impl SchoolNotice {
    fn display(&self) {
        // ...
    }
}
```

### The `Option<T>` Enum (No `null` in Rust!)
Rust does not have a `null` value. Instead, the standard library defines `Option<T>` (automatically available everywhere—no `use` needed):

```rust
enum Option<T> {
    None,
    Some(T),
}
```
- **`Some(value)`** means a value is present.
- **`None`** means no value is present.
- Because `Option<T>` and `T` are **different types**, the compiler forces you to handle the `None` case before using the inner `T`, preventing null-pointer crashes.

---

## 6.2 The `match` Control Flow Construct

`match` compares a value against a series of **patterns** and runs the code for the **first** matching pattern.

```rust
match payment {
    PaymentMethod::Cash => println!("Paid with cash"),
    PaymentMethod::Upi(upi_id) => println!("Paid via UPI: {upi_id}"),
    PaymentMethod::Card { network, last4 } => {
        println!("Paid with {:?} ending in {last4}", network);
    }
}
```

### Key Rules of `match`
1. **Patterns Can Bind to Values:** Variables like `upi_id`, `network`, and `last4` extract the data stored inside the matched enum variant.
2. **Matching on `Option<T>`:**
   ```rust
   match discount {
       Some(amount) => println!("Discount applied: ₹{amount}"),
       None => println!("No discount"),
   }
   ```
3. **Matches Are Exhaustive:** Every possible variant **must** be covered. If you forget even one variant, Rust refuses to compile.
4. **Catch-All Patterns and `_`:**
   - **`other => ...`** catches all remaining values and **binds** the value to `other` so you can use it.
   - **`_ => ...`** catches all remaining values and **ignores** the value (no variable bound).
   - **`_ => ()`** explicitly does **nothing** for all other cases (unit value `()`).

---

## 6.3 Concise Control Flow with `if let` and `let...else`

### `if let` (When You Only Care About One Pattern)
Instead of writing a full `match` with `_ => ()` when you only want to handle one variant, use `if let` (with an optional `else`):

```rust
if let Some(code) = promo_code {
    println!("Promo code applied: {code}");
} else {
    println!("No promo code entered.");
}
```
- Less boilerplate than `match`, but gives up exhaustiveness checking.

### `let...else` (Staying on the "Happy Path")
`let...else` extracts a pattern into a variable for the rest of the function, or **diverges** (`return`, `break`, `continue`, etc.) in the `else` block if it doesn't match:

```rust
fn apply_cashback(voucher: Option<u32>) {
    let Some(amount) = voucher else {
        println!("No cashback voucher available.");
        return;
    };

    // `amount` is available directly here without extra nesting!
    println!("Cashback credited: ₹{amount}");
}
```

---

## Example Files in This Folder

| File | Domain | Chapter 6 Concepts Covered |
| :--- | :--- | :--- |
| [01_defining_enums.rs](./01_defining_enums.rs) | School System | Basic enum (`GradeLevel`), enum variants with data (`SchoolNotice`), `impl` method on an enum, and `Option<T>` (`Some` / `None`) |
| [02_match_and_if_let.rs](./02_match_and_if_let.rs) | Bank Transactions | `match` with nested enums & value binding, exhaustive matching, catch-all (`other`) & `_` placeholder, `if let ... else`, and `let ... else` |

## How to Run

Open either `.rs` file and press **`Ctrl+Shift+B`**, or run:
```bash
rustc --edition 2024 01_defining_enums.rs && ./01_defining_enums
rustc --edition 2024 02_match_and_if_let.rs && ./02_match_and_if_let
```
