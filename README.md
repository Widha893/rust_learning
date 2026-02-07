# Learn Cargo Project - Rust Memory Safety Demonstration

A comprehensive demonstration project showcasing Rust's memory safety features. This project explores how Rust's ownership system, borrowing rules, and compile-time checks prevent common memory-related bugs that plague other systems programming languages.

## 🎯 Purpose

This project serves as a practical introduction to Rust's memory safety guarantees, demonstrating how the language prevents:
- Use-after-free errors
- Data races
- Null pointer dereferences
- Buffer overflows
- Memory leaks

## 🚀 Getting Started

### Prerequisites

- Rust toolchain installed (install from [rustup.rs](https://rustup.rs/))
- Cargo (comes with Rust)

### Building the Project

```bash
# Build the project
cargo build

# Build in release mode (optimized)
cargo build --release
```

### Running the Project

```bash
# Run the project
cargo run

# Or run the compiled binary directly
cargo run --release
```

### Running Tests

```bash
# Check for compilation errors
cargo check

# Run clippy linter
cargo clippy

# Format the code
cargo fmt
```

## 📚 Memory Safety Features Demonstrated

### Test 1: Ownership System
**Prevents:** Use-after-free errors

Demonstrates how Rust's ownership system automatically manages memory. When ownership is moved, the original variable can no longer be used, preventing dangling pointers and use-after-free bugs.

### Test 2: Borrowing Rules
**Prevents:** Data races

Shows how Rust's borrowing rules prevent multiple mutable references or mixing mutable and immutable references, eliminating data races at compile time.

### Test 3: No Null Pointers
**Prevents:** Null pointer dereferences

Rust doesn't have null pointers! Instead, it uses `Option<T>` which forces you to handle the "no value" case explicitly, preventing null pointer dereferences.

### Test 4: Array Bounds Checking
**Prevents:** Buffer overflows

Demonstrates safe array access using `.get()` which returns `Option<T>`, allowing safe handling of out-of-bounds access without undefined behavior.

### Test 5: Automatic Memory Management (RAII)
**Prevents:** Memory leaks

Shows how Rust automatically frees resources when they go out of scope using RAII (Resource Acquisition Is Initialization), eliminating the need for manual memory management.

## 🔍 Code Examples

The project includes commented examples of code that **won't compile** in Rust, demonstrating how the compiler prevents unsafe memory operations:

- Ownership violations
- Borrowing rule violations
- Lifetime issues

Uncomment the examples at the bottom of `main.rs` to see these compile-time errors in action!

## 📖 Learning Resources

- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)

## 🛠️ Project Structure

```
learn_cargo_project/
├── Cargo.toml          # Project configuration and dependencies
├── Cargo.lock          # Locked dependency versions
├── README.md           # This file
└── src/
    └── main.rs         # Main source code with memory safety demonstrations
```

## 📝 Notes

- This project uses Rust edition 2024
- No external dependencies are required
- All examples are designed to compile and run successfully
- The commented examples show code that would cause compile-time errors

## 🤝 Contributing

Feel free to experiment with the code! Try:
- Uncommenting the error examples to see compile-time errors
- Adding your own memory safety tests
- Modifying the examples to explore Rust's safety features

## 📄 License

This is an educational project. Feel free to use and modify as needed for learning purposes.

---

**Happy Rusting! 🦀**

