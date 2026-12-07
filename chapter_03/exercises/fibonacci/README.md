# Fibonacci Number Generator

A learning project from Chapter 3 (_Control Flow_) of [The Rust Programming Language](https://rust-lang.org).

## Description

An interactive CLI program that generates the $n$-th Fibonacci number in a continuous loop using `u128` to support large values (up to $n = 186$).

## Features

- Calculates the $n$-th Fibonacci number using an iterative approach
- Interactive continuous loop with input validation
- Automatic terminal screen clearing via the [`clearscreen`](https://crates.io) crate
- Graceful exit by entering `q`

## Usage

Make sure you have [Rust and Cargo](https://rust-lang.org) installed, then run:

```bash
cargo run
```

Enter a positive integer to get the corresponding Fibonacci number, or type `q` to quit.

## Progress

- [x] Initialize project (`cargo new`)
- [x] Implement Fibonacci calculation (`u128`)
- [x] Handle user input with validation
- [x] Add interactive loop and screen clearing
