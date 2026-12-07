use std::io;

fn main() {
    loop {
        clearscreen::clear().unwrap();
        println!("Enter the Fibonacci number index (n):");
    
        let mut input = String::new();
    
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line!");
    
        let t_input = input.trim();

        if t_input == "q" {
            break;
        }
        
        let n: u32 = match t_input.parse() {
            Ok(n) => n,
            Err(_) => continue,
        };
        
        let result = finobachi(n);
        println!("The {n}th Fibonacci number is: {result}");

        println!("Press Enter to continue...");

        io::stdin().read_line(&mut String::new()).unwrap();
    }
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
