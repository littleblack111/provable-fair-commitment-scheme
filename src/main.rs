use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    io::{self, Write},
};

use clap::Parser;
use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};

fn input() -> String {
    _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input
        .trim()
        .to_string()
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name to greet
    #[arg(
        short, long
    )]
    r#gen: bool,

    /// Number of times to greet
    #[arg(
        short, long
    )]
    verify: bool,
}

fn generate() {
    let mut sel = [
        1, 2, 3,
    ];
    let seed: u64 = rand::rng().random();
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    let hashed = hasher.finish();
    println!("Generated hashed seed {hashed}");
    let mut rng = StdRng::seed_from_u64(seed);
    sel.shuffle(&mut rng);
    print!("Choose: ");
    let input: i32 = input()
        .parse()
        .unwrap();
    println!(
        "Server selected: {}",
        sel[0]
    );
    if sel[0] == input {
        println!("You win!");
    } else {
        println!("You lose!");
    }
    println!("Seed: {seed}");
}

fn verify() {
    let mut sel = [
        1, 2, 3,
    ];
    print!("Enter seed: ");
    let seed = input()
        .parse::<u64>()
        .unwrap();
    print!("Enter hashed seed: ");
    let hashed = input()
        .parse::<u64>()
        .unwrap();
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    if hasher.finish() == hashed {
        println!("Hashed seed matches!");
        let mut rng = StdRng::seed_from_u64(seed);
        sel.shuffle(&mut rng);
        println!(
            "Shuffled selection: {}",
            sel[0]
        );
    } else {
        println!("Hashed seed does not match!");
        println!("Quitting");
    };
}

fn main() {
    let args = Args::parse();
    if args.r#gen {
        println!(
            "{:#?}",
            generate()
        );
    } else if args.verify {
        println!(
            "{:#?}",
            verify()
        );
    }
}
