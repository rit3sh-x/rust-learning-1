use rand::prelude::*;
use std::cmp::Ordering;
use std::io::{self, Write};

fn main() {
    println!("Welcome to the guessing game!");
    let random_value: u32 = rand::rng().random_range(1..=100);

    loop {
        print!("Enter your guess (1-100): ");

        if let Err(e) = io::stdout().flush() {
            println!("Error flushing output: {e}");
            return;
        }

        let mut guess = String::new();

        if let Err(e) = io::stdin().read_line(&mut guess) {
            println!("Error reading input: {e}");
            return;
        }

        let guessed_number = match guess.trim().parse::<u32>() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number.");
                continue;
            }
        };

        match guessed_number.cmp(&random_value) {
            Ordering::Equal => {
                println!("Correct! You guessed the number.");
                break;
            }
            Ordering::Greater => println!("Too high! Try a smaller number."),
            Ordering::Less => println!("Too low! Try a larger number."),
        }
    }
}
