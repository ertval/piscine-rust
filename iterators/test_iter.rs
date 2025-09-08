use iterators::*;

fn main() {
    println!("Testing Collatz iterator:");
    
    // Test with n=7 (which should have 16 steps according to the expected output)
    let iter = Collatz::new(7);
    let values: Vec<u64> = iter.collect();
    println!("Collatz(7) sequence: {:?}", values);
    println!("Count: {}", values.len());
    println!("Steps (count - 1): {}", values.len() - 1);
    println!("collatz(7) function result: {}", collatz(7));
    
    // Test with n=12 (which should have 9 steps)
    let iter = Collatz::new(12);
    let values: Vec<u64> = iter.collect();
    println!("\nCollatz(12) sequence: {:?}", values);
    println!("Count: {}", values.len());
    println!("Steps (count - 1): {}", values.len() - 1);
    println!("collatz(12) function result: {}", collatz(12));
}
