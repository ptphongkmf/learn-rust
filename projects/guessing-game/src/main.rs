use rand::RngExt;
use std::cmp::Ordering;
use std::io::{self, Write};

fn main() {
    println!("Guess the number!");

    let secret_num = rand::rng().random_range(1..=100);

    loop {
        print!("Choose your number: ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut guess_num = String::new();

        io::stdin()
            .read_line(&mut guess_num)
            .expect("Failed to read line");

        let guess_num: u32 = match guess_num.trim().parse() {
            Err(error) => {
                println!("Invalid input: {error}");
                continue;
            }
            Ok(num) => num,
        };

        println!("You guessed: {guess_num}");

        match guess_num.cmp(&secret_num) {
            Ordering::Equal => {
                println!("You win!");
                break;
            }
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
        }
    }
}
