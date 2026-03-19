# Overview

Rust Choice Adventure is a terminal-based, choice-driven fantasy RPG. The player navigates a short story by making decisions at each scene. Choices affect health, treasure, and which ending the player receives. The game demonstrates core Rust language concepts including variables, expressions, conditionals, loops, functions with ownership and references, data structures (Vec, HashMap), and object-oriented techniques using struct and impl.

I built this project to deepen my understanding of Rust's ownership model, memory safety, and idiomatic patterns. Creating a small game provided a concrete context for practicing struct design, borrowing, and collection types without the complexity of a larger application.

# Development Environment

- **Tools**: Cargo (Rust's package manager and build system), VS Code
- **Language**: Rust (edition 2021)
- **Libraries**: Standard library only (`std`); no external crates

# Useful Websites

- [The Rust Programming Language (The Book)](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rust Standard Library Documentation (docs.rs)](https://docs.rs/)
- [Rustlings - Small Exercises](https://github.com/rust-lang/rustlings)

# Future Work

- Add save/load functionality to persist game state
- Expand the story with more scenes and branching paths
- Implement difficulty levels that adjust health and treasure values
- Add ASCII art for scene descriptions
- Use a LinkedList for inventory to demonstrate another collection type
