use std::io;

fn main() {
    println!("Enter the Fibonacci number index (n):");

    let mut n = String::new();

    io::stdin()
        .read_line(&mut n)
        .expect("Failed to read line!");

    
}

fn finobachi(n: u32) -> u32 {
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
