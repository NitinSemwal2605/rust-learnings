# Chapter 5: Using Structs to Structure Related Data

Detailed guide and runnable management-system examples based on *The Rust Programming Language* — [Chapter 5: Using Structs](https://doc.rust-lang.org/book/ch05-00-structs.html).

---

## 5.1 Defining and Instantiating Structs

A **struct** groups multiple related values (possibly of different types) into one meaningful custom type using named **fields**.

```rust
struct Member {
    id: u32,
    name: String,
    active: bool,
}
```

- **Instantiation:** Provide `field: value` pairs inside `{}` (order does not have to match the definition).
- **Dot Notation & Mutability:** Access fields with `member.name`. To modify any field, the **entire instance** must be `mut` (Rust does not allow marking only individual fields `mut`).
- **Field Init Shorthand:** When a variable or parameter has the exact same name as a struct field, write `name,` instead of `name: name,`.

### Struct Update Syntax (`..`)
Create a new instance by reusing fields from an existing one (`..other` must come last):
```rust
let member2 = Member {
    id: 102,
    name: String::from("Meera"),
    ..member1
};
```
- **Ownership rule:** `..` **moves** non-`Copy` fields (like `String`) and **copies** `Copy` fields (like `u32`, `f64`, `bool`).
- If only `Copy` fields are taken from `member1`, `member1` remains valid; if a `String` field is moved out, `member1` can no longer be used as a whole.

### Tuple Structs
Structs with a type name but **unnamed fields**:
```rust
struct ShelfCode(String, u16);
let shelf = ShelfCode(String::from("CS"), 12);
// Access by index: shelf.0, shelf.1
```
- Even if two tuple structs have identical field types (e.g. `BranchCode(String, u16)` vs. `ShelfCode(String, u16)`), they are **distinct types** and cannot be mixed up.

### Unit-Like Structs
Structs with **no fields** (`struct LibraryBadge;`):
- Useful when you want to implement a trait on a type or create a marker/badge without storing any data.

### Ownership of Struct Data
- Structs typically **own** their data (using `String` instead of `&str`) so each instance owns its fields as long as the struct itself is valid.
- Storing references inside a struct is possible, but requires **lifetimes** (covered in Chapter 10).

---

## 5.2 An Example Program Using Structs (`Debug` & `dbg!`)

Using structs instead of loose variables or plain tuples makes code self-documenting because fields have names instead of `.0` / `.1`.

- **Printing Structs:** Structs do not implement `Display` (`{}`) by default because there isn't one obvious format for every type.
- **Deriving `Debug`:** Add `#[derive(Debug)]` above the struct definition to print it for debugging:
  - `{:?}` — compact single-line debug output
  - `{:#?}` — pretty-printed multi-line debug output
  - `dbg!(&value)` — prints the file, line number, expression, and value to `stderr` (and returns ownership of the expression's value; pass `&value` to avoid moving ownership).

---

## 5.3 Method Syntax (`impl` Blocks)

**Methods** are functions defined inside an `impl` block that belong to a struct and take `self` as their first parameter.

| First Parameter | Meaning | When to use |
| :--- | :--- | :--- |
| `&self` | Immutable borrow | Reading fields without modifying (`display_status`, `balance`) |
| `&mut self` | Mutable borrow | Modifying fields in place (`deposit`, `checkout`) |
| `self` | Takes ownership | Consuming/transforming the struct so it can't be used again (`close_account`) |

- **`Self` alias:** Inside `impl Book`, `Self` refers to `Book`.
- **No `->` Operator (Automatic Referencing & Dereferencing):** Unlike C/C++, Rust has no `->` operator. When you call `account.deposit(50.0)`, Rust automatically adds `&`, `&mut`, or `*` to match the method's `self` signature.
- **Getters (Same Name as Field):** A method can share a field's name (e.g., `account.balance()` vs. `account.balance`), often used to expose read-only access while keeping fields private in modules.
- **Multiple Parameters:** Methods can take additional parameters after `self`, including references to other structs (e.g., `transfer_to(&mut self, recipient: &mut BankAccount, amount: f64)`).
- **Associated Functions:** Functions inside `impl` that **do not** take `self` (e.g., constructors like `Book::new(...)` or `BankAccount::open(...)`), called using `::`.
- **Multiple `impl` Blocks:** A struct can have multiple `impl` blocks (useful for organizing methods, and later for generic/trait implementations).

---

## Programs in This Folder

| File | Chapter Section | Concepts Demonstrated |
| :--- | :--- | :--- |
| [01_defining_structs.rs](./01_defining_structs.rs) | 5.1 Defining Structs | `User` struct, `mut` + dot notation, field init shorthand (`build_user`), struct update syntax (`..user1`), tuple structs (`Color`, `Point`), unit-like struct (`AlwaysEqual`) |
| [02_rectangle_methods.rs](./02_rectangle_methods.rs) | 5.2 & 5.3 Debug & Methods | `Rectangle` with `#[derive(Debug)]`, `{:?}` / `{:#?}` / `dbg!`, `area(&self)`, `can_hold(&self, &Rectangle)`, `scale(&mut self)`, `Rectangle::square(size)`, multiple `impl` blocks |
| [03_student_management_simple.rs](./03_student_management_simple.rs) | Full Simple Example | Simple `Student` program combining `Student::new`, `&self` (`grade`, `print_report`), `&mut self` (`add_bonus_marks`), and `#[derive(Debug)]` |
| [04_bank_practice.rs](./04_bank_practice.rs) | Interactive Bank Practice | Interactive CLI combining Ch. 1–5: `loop`, `match`, `stdin`, `BankAccount`, `BranchCode` tuple struct, `BankBanner` unit struct, `..template` update syntax, `&self` / `&mut self` / `self` (`close_account`), and multiple `impl` blocks |

## How to Run

Open any `.rs` file in the editor and press **`Ctrl+Shift+B`**, or compile directly with:

```bash
rustc --edition 2024 01_defining_structs.rs && ./01_defining_structs
rustc --edition 2024 02_rectangle_methods.rs && ./02_rectangle_methods
rustc --edition 2024 03_student_management_simple.rs && ./03_student_management_simple
rustc --edition 2024 04_bank_practice.rs && ./04_bank_practice
```
