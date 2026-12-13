# About Rust & Why Use It

**Rust** is a modern, statically typed, ahead-of-time compiled systems programming language focused on **performance**, **memory safety**, and **fearless concurrency**—without using a garbage collector.

### Why Rust vs. C / C++ (C-like Systems Languages)
- **Memory safety without a garbage collector:** C and C++ rely on manual memory management, making bugs like null-pointer dereferences, dangling pointers (use-after-free), and buffer overflows easy to introduce. Rust's **ownership and borrowing** rules catch these at **compile time**.
- **Fearless concurrency:** Rust prevents data races at compile time, whereas C/C++ leave thread-safety bugs to runtime debugging.
- **No silent undefined behavior (UB) by default:** Safe Rust forbids UB; low-level hardware/FFI work is explicitly isolated inside `unsafe` blocks.
- **Modern built-in tooling:** Instead of wrestling with `Makefile`s, CMake, and manual dependency setup, Rust ships with `cargo` (build + package manager), `rustfmt` (formatter), `clippy` (linter), and built-in unit testing.
- **Clear compiler errors:** `rustc` gives detailed diagnostics that often tell you how to fix the issue.

### Why Rust vs. Python
- **Native speed & low memory:** Python is interpreted and dynamically typed, whereas Rust compiles directly to native machine code—typically orders of magnitude faster with minimal, predictable memory usage.
- **Compile-time bug catching:** Python catches type errors, missing attributes, or `None` errors only when that code path runs. Rust's strong static type system, `Option<T>`, and `Result<T, E>` force you to handle edge cases before the program ever runs.
- **True multi-core parallelism:** Standard Python (CPython) has the Global Interpreter Lock (GIL), which limits CPU-bound threads to one core at a time. Rust runs across all CPU cores safely with zero data races.
- **Single-binary deployment:** Rust compiles to a standalone executable with no interpreter, `venv`, or dependency runtime required on the target machine. *(Python remains great for quick scripts and notebooks; Rust shines when you want high performance, reliability, and scale—and is even used to write fast Python extensions via PyO3.)*

---

# Chapter 1: Getting Started

Notes based on *The Rust Programming Language* — [Chapter 1: Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html).

---

## 1.1 Installation

- **`rustup`** is Rust's command-line tool for installing and managing Rust versions and toolchains.
- **Linux / macOS install:**
  ```bash
  curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
  ```
- **Windows install:** Download and run the installer from `https://www.rust-lang.org/tools/install` (also requires Visual Studio C++ build tools for the linker).
- **Linker requirement:** Rust needs a linker (usually provided by a C compiler):
  - **Linux:** Install `gcc` or `clang` (e.g., `build-essential` on Ubuntu).
  - **macOS:** `xcode-select --install`
- **Verify installation:**
  ```bash
  rustc --version
  # Output format: rustc x.y.z (abcabcabc yyyy-mm-dd)
  ```
  If not found, verify your `PATH` includes `$HOME/.cargo/bin` (`echo $PATH` on Linux/macOS, `echo %PATH%` in CMD, `echo $env:Path` in PowerShell).
- **Update & Uninstall:**
  ```bash
  rustup update          # Update to latest stable Rust
  rustup self uninstall  # Uninstall Rust and rustup
  ```
- **Offline Documentation:**
  ```bash
  rustup doc             # Opens local offline docs & book in browser
  ```
- **Caching Book Dependencies for Offline Work:**
  ```bash
  cargo new get-dependencies
  cd get-dependencies
  cargo add rand@0.10.1 trpl@0.2.0
  # Afterwards you can pass --offline to cargo commands
  ```

---

## 1.2 Hello, World!

### File Naming & Basic Program
- Rust source files end with **`.rs`**.
- Multi-word filenames use `snake_case` (e.g., `hello_world.rs`, not `helloworld.rs`).

```rust
fn main() {
    println!("Hello, world!");
}
```

### Anatomy of a Rust Program
1. **`fn main()`** — Defines the `main` function, which is always the first code that runs in every executable Rust program. `()` means no parameters.
2. **`{}`** — Curly brackets wrap every function body. Good style puts `{` on the same line as `fn main()` with one space before it.
3. **`println!(...)`** — Calls a Rust **macro** (indicated by `!`). A normal function call would be `println(...)` without `!`. Macros can extend Rust syntax and don't always follow the same rules as functions.
4. **`"Hello, world!"`** — String literal passed as an argument to `println!`.
5. **`;`** — Semicolon ends the expression/statement; most lines in Rust end with `;`.
6. **`rustfmt`** — Built-in automatic code formatter to keep standard Rust style.

### Compiling & Running Directly with `rustc`
Rust is an **ahead-of-time compiled** language (you compile once into a standalone executable, then run it anywhere without needing Rust installed):

```bash
rustc main.rs
./main          # Linux / macOS (.\main on Windows)
```

- On Linux/macOS, `rustc main.rs` produces the `main` binary.
- On Windows, it produces `main.exe` and `main.pdb` (debug symbols).

---

## 1.3 Hello, Cargo!

**Cargo** is Rust's build system and package manager. It handles building code, downloading libraries (**crates** / dependencies), and compiling them.

```bash
cargo --version
```

### Creating a Project
```bash
cargo new hello_cargo
cd hello_cargo
```

This creates:
- `Cargo.toml` — Project configuration file in **TOML** (*Tom's Obvious, Minimal Language*) format
- `src/main.rs` — Source code (Cargo expects all source files inside `src/`)
- `.git/` and `.gitignore` — Initialized automatically unless already inside a Git repo (override with `cargo new --vcs=...`)

> **Tip:** To convert an existing non-Cargo project, move source files into `src/` and run `cargo init` to generate `Cargo.toml`.

### Inside `Cargo.toml`
```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```
- `[package]` — Configures package metadata (`name`, `version`, `edition`).
- `[dependencies]` — Lists external crates your project depends on.

### Building, Checking & Running
Cargo commands work identically across Linux, macOS, and Windows:

| Command | What it does | Output location |
| :--- | :--- | :--- |
| `cargo build` | Compiles debug build & creates/updates `Cargo.lock` | `target/debug/<name>` |
| `cargo run` | Compiles (only if files changed) and runs the binary | `target/debug/<name>` |
| `cargo check` | Fast compile check without generating an executable | *(none)* |
| `cargo build --release` | Compiles with optimizations (slower build, faster runtime) | `target/release/<name>` |

- **`Cargo.lock`:** Automatically generated on first build; tracks exact dependency versions for reproducible builds. Do not edit manually.
- **When to use each:**
  - Use `cargo check` frequently while coding for fast feedback.
  - Use `cargo run` to compile and run during development.
  - Use `cargo build --release` when shipping or benchmarking performance.

### Working with Existing Projects
```bash
git clone example.org/someproject
cd someproject
cargo build
```
