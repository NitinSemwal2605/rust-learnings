# Rust Learnings

A personal repository documenting my journey learning **Rust**—covering core concepts, notes from *The Rust Programming Language*, and hands-on mini-projects.

## Repository Structure

| Module | Topic | Highlights |
| :--- | :--- | :--- |
| [01_Basics](./01_Basics) | Getting Started & Tooling | [Notes](./01_Basics/01_Getting_Started.md), [Hello.rs](./01_Basics/Hello.rs), [hellocargo](./01_Basics/hellocargo) |
| [02_NumberGuessing](./02_NumberGuessing) | Number Guessing Game | [Project README](./02_NumberGuessing/README.md), [src/main.rs](./02_NumberGuessing/src/main.rs) |

## Getting Started

### 1. Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Verify the installation:
```bash
rustc --version
cargo --version
```

### 2. Run a Project
For a **Cargo project** (e.g. `02_NumberGuessing`):
```bash
cd 02_NumberGuessing
cargo run
```

For a **standalone `.rs` file** (e.g. `01_Basics/Hello.rs`):
```bash
rustc 01_Basics/Hello.rs
./Hello
```

## Common Cargo Commands

| Command | Description |
| :--- | :--- |
| `cargo new <name>` | Create a new Cargo project |
| `cargo check` | Fast compile check without building a binary |
| `cargo build` | Compile debug binary (`target/debug/`) |
| `cargo run` | Compile and run the project |
| `cargo fmt` | Format code using `rustfmt` |
| `cargo clippy` | Run the Rust linter |

## Resources

- [The Rust Programming Language ("The Book")](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)
