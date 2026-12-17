# Chapter 4: Understanding Ownership

Notes based on *The Rust Programming Language* — [Chapter 4: Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html).

**Ownership** is Rust's core feature: it lets Rust guarantee **memory safety at compile time** without needing a garbage collector or manual `free()` calls.

---

## 4.1 What Is Ownership?

### The Stack vs. The Heap
- **Stack:** Stores values of **known, fixed size** (e.g. `i32`, `bool`, `char`). Fast, LIFO (Last-In, First-Out).
- **Heap:** Stores data whose size is **unknown at compile time or can grow** (e.g. `String`, `Vec<T>`). Allocating on the heap finds free space, marks it as in use, and returns a **pointer** (stored on the stack).

### The 3 Ownership Rules
1. Each value in Rust has an **owner**.
2. There can only be **one owner at a time**.
3. When the owner goes **out of scope**, the value is **dropped** (freed automatically via `drop`).

### Variable Scope & `String`
- A string literal (`let s = "hello";`) is hardcoded into the binary and is **immutable** (`&str`).
- `String::from("hello")` allocates memory on the **heap** so text can be mutated (`push_str`, etc.) and freed automatically when its owner leaves scope (`}`).

### Move, Scope/Assignment, Clone & Copy
| Concept | What happens | Real-life analogy |
| :--- | :--- | :--- |
| **Move** (`let s2 = s1;`) | Pointer/length/capacity on the stack are copied; `s1` is **invalidated** so only `s2` frees the heap memory (prevents double-free). | Handing over a physical house key—you no longer hold it. |
| **Reassignment** (`s = String::from("new");`) | The old value in `s` is **dropped immediately** before `s` owns the new value. | Replacing an old library book with a new one (returning the old one first). |
| **Clone** (`let s2 = s1.clone();`) | **Deep copies** the heap data so both `s1` and `s2` own independent copies. | Photocopying a contract—both people have their own copy. |
| **Copy** (`let y = x;`) | Stack-only types (`i32`, `f64`, `bool`, `char`, tuples of `Copy` types) are trivially copied; `x` stays valid. | Writing down a friend's room number on another sticky note. |

### Ownership and Functions
- Passing a heap value (`String`) to a function **moves** ownership into the function parameter (dropped when the function ends).
- Passing a `Copy` value (`i32`) **copies** it; the caller keeps using the original.
- Returning a value from a function **transfers ownership** back to the caller.

> **Examples:** [01_ownership_and_move.rs](./01_ownership_and_move.rs) and [02_ownership_and_functions.rs](./02_ownership_and_functions.rs)

---

## 4.2 References and Borrowing

Instead of transferring ownership to a function and returning it back, we can pass a **reference** (`&`). Creating a reference is called **borrowing**—you can read/use the value without owning it, so it isn't dropped when the reference goes out of scope.

### Immutable vs. Mutable References
- **Immutable reference (`&T`):** Read-only access. You can have **many** `&T` at the same time.
- **Mutable reference (`&mut T`):** Read-write access. Requires the variable itself to be `mut`.

### The Rules of References
1. At any given time, you can have **either** **one mutable reference** (`&mut T`) **or** **any number of immutable references** (`&T`).
2. References must **always be valid** (no **dangling references**—Rust prevents returning `&T` to a local variable that gets dropped when the function ends).

> **Why?** Preventing simultaneous `&mut` (or `&mut` + `&`) at compile time eliminates **data races** before your code ever runs.
>
> **Note on scope:** A reference's scope ends at the **last place it is used** (not necessarily the closing `}`), so you can create a `&mut` after all `&` uses are finished.

> **Example:** [03_references_and_borrowing.rs](./03_references_and_borrowing.rs)

---

## 4.3 The Slice Type

A **slice** lets you reference a **contiguous sequence of elements** in a collection (like part of a `String` or an array) rather than the whole collection. A slice is a kind of reference, so it **does not have ownership**.

### String Slices (`&str`)
- Syntax: `&s[start..end]` (byte range, exclusive of `end`; shortcuts: `&s[..end]`, `&s[start..]`, `&s[..]`).
- **Safety benefit:** Because a `&str` is tied to the original `String` via borrowing, Rust **forbids mutating/clearing** the `String` while a slice is still in use (preventing stale indices or invalid pointers).
- **String literals are slices:** `let s = "Hello";` has type `&str` pointing directly into the compiled binary.
- **Best practice for function parameters:** Prefer `fn first_word(s: &str) -> &str` over `&String`, because it accepts **both** `&String` (via deref coercion) and `&str` literals/slices.

### Other Slices (`&[T]`)
- Slices work on arrays and `Vec<T>` too: `let slice: &[i32] = &arr[1..4];`.
- Internally stores a pointer to the first element and a length.

> **Example:** [04_slices.rs](./04_slices.rs)
