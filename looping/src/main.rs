use std::io::{self, Write};

fn main() {
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    let correct = "the letter e";
    let mut attempts = 0u32;

    loop {
        println!("{}", riddle);

        // prompt
        print!("");
        io::stdout().flush().ok();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                attempts = attempts.saturating_add(1);
                let answer = input.trim().to_lowercase();
                if answer == correct {
                    println!("Number of trials: {}", attempts);
                    break;
                }
                // otherwise continue the loop and print the riddle again
            }
            Err(_) => {
                // On read error, just continue and allow retries
                continue;
            }
        }
    }
}
