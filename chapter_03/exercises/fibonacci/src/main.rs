use std::io;

fn main() {
    println!("Enter the Fibonacci number index (n):");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line!");

    let n: u32 = input
        .trim()
        .parse()
        .expect("Please enter a positive integer!");

    let result = finobachi(n);
    println!("The {n}th Fibonacci number is: {result}")
}

fn finobachi(n: u32) -> u128 {
    if n == 0 {
        return 0;
    }

    let mut prev = 0;
    let mut curr = 1;

    for _ in 1..n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    curr
}
