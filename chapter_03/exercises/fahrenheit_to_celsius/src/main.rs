use std::io;

fn convert(f: f64) -> f64 {
    (f - 32.0) / 1.8
}

fn main() {
    loop {
        println!("Enter temperature in Fahrenheit: ");

        let mut f = String::new();

        io::stdin()
            .read_line(&mut f)
            .expect("Failed to read line!");

        let trimmed = f.trim();
        if trimmed == "quit" {
            break;
        }
        
        let f: f64 = match trimmed.parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        let c = convert(f);

        println!("Temperature in Celsius: {c:.2}");
    }
}
