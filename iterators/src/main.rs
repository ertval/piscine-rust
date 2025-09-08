use iterators::*;

fn main() {
    println!("{:?}", collatz(0));
    println!("{:?}", collatz(1));
    println!("{:?}", collatz(4));
    println!("{:?}", collatz(5));
    println!("{:?}", collatz(6));
    println!("{:?}", collatz(7));
    println!("{:?}", collatz(12));
    
    // Additional debugging to understand the iterator behavior
    println!("\n--- Debug Information ---");
    
    // Let's see what happens with n=7 since that might be causing the 29 vs 28 issue
    let seq7: Vec<Collatz> = Collatz::new(7).collect();
    let values7: Vec<u64> = seq7.iter().map(|c| c.v).collect();
    println!("Sequence for n=7: {:?}", values7);
    println!("Iterator count for n=7: {}", seq7.len());
    println!("Collatz steps for n=7: {}", collatz(7));
    
    // Test a few more values to understand the pattern
    for n in [3, 5, 6, 12, 16] {
        let iter_count = Collatz::new(n).count();
        let steps = collatz(n);
        println!("n={}: iterator count={}, collatz steps={}", n, iter_count, steps);
    }
}
