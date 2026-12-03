# Functions in Rust (Chapter 3)

This is a practice project created while reading _The Rust Programming Language_ book (Chapter 3) to learn and test how functions work in Rust.

## What it does

This repository contains a collection of standalone examples exploring different aspects of Rust functions—from basic declarations and parameter passing to blocks, expressions, and return values.

### Included examples

- `another_function.rs` — Declaring and calling a basic function.
- `assignment_via_fn.rs` — Assigning function return values to variables.
- `blocks_in_rust.rs` — Using code blocks `{}` as expressions.
- `plus_one.rs` — Returning values from functions without a semicolon.
- `value_transfer1.rs` & `value_transfer2.rs` — Passing arguments and transferring values into functions.

## How to run

1. Make sure you have Rust and Cargo installed.
2. Navigate to this folder:
   ```bash
   cd functions
   ```
3. Run a specific example using the `--bin` flag (assuming examples are placed in `src/bin/`):
   ```bash
   cargo run --bin plus_one
   ```
   _(Replace `plus_one` with any other example name without the `.rs` extension)._

## Concepts learned

- Declaring and calling functions using the `fn` keyword.
- Defining function parameters and specifying their data types.
- Understanding the difference between **statements** and **expressions** (including `{}` blocks).
- Returning values from functions using the `->` syntax (and implicit returns without a semicolon).
