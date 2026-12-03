# Variables and Mutability (Chapter 3)

**This is my practice project exploring variables and mutability in Rust.** It was created while reading the [The Rust Programming Language](https://rust-lang.org) book.

## What it does

It demonstrates two core concepts in Rust: changing variable values using the `mut` keyword and reusing variable names via shadowing (implemented in the `darkening` function). The program prints the changing values of `x` to the console across different scopes.

## How to run

Make sure you have Rust and Cargo installed.

1. Navigate to this folder:
   ```bash
   cd variables
   ```
2. Run the project:
   ```bash
   cargo run
   ```

## Code

Here is the source code in `src/main.rs`:

```rust
fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    darkening();
}

fn darkening() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
```
