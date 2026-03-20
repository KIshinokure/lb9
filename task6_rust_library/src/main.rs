use fibonacci_lib::fibonacci;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <n>", args[0]);
        std::process::exit(1);
    }
    
    let n: i32 = args[1].parse().expect("Please provide a valid integer");
    let result = fibonacci(n);
    
    println!("Fibonacci({}) = {}", n, result);
}