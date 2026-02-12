use std::fs::File;
use std::io::{BufRead, BufReader, Result};

pub mod historian_hysteria;
pub mod mull_it_over;
pub mod print_queue;

use argh::FromArgs;

#[derive(FromArgs)]
/// Solve the puzzle!
struct Args {
    /// the puzzle of dayN
    #[argh(option, short = 'd')]
    day: usize,

    #[argh(positional)]
    filename: String,

    /// an optional part for multi-part day
    #[argh(option, short = 'p')]
    part: Option<usize>,
}

fn main() -> Result<()> {
    let args: Args = argh::from_env();
    let file = File::open(args.filename)?;
    let reader = BufReader::new(file);
    let lines = reader.lines().map(|x| x.unwrap());

    // All dayN implementation accepts a file, and uses BufReader
    // to facilitate the testing.
    let suffix = match args.part {
        Some(value) => format!("Part {} ", value),
        None => "".to_string(),
    };
    let part = match args.part {
        Some(value) => value,
        None => 1,
    };

    let titles = [
        "placeholder",
        "Historian Hysteria",
        "Day2",
        "Mull it over",
        "Ceres Search",
        "Print Queue",
    ];

    println!("--- Day {} {} {}---", args.day, titles[args.day], suffix);
    let result: Option<i64> = match args.day {
        1 => historian_hysteria::main(lines, part),
        3 => mull_it_over::main(lines, part),
        5 => print_queue::main(lines, part),
        _ => None,
    };

    match result {
        Some(value) => println!("The result is {value}"),
        None => println!("Please specify a legit dayN."),
    }

    Ok(())
}
