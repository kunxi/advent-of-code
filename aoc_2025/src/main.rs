use env_logger;
use std::fs::File;
use std::io::{BufReader, Result};

pub mod cafeteria;
pub mod factory;
pub mod gift_shop;
pub mod laboratories;
pub mod lobby;
pub mod moive_theater;
pub mod playground;
pub mod printing_department;
pub mod reactor;
pub mod secret_entrance;
pub mod trash_compactor;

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
    env_logger::init();

    let args: Args = argh::from_env();
    let file = File::open(args.filename)?;
    let mut reader = BufReader::new(file);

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
        "Secret Entrance",
        "Gift Shop",
        "Lobby",
        "Printing Department",
        "Cafeteria",
        "Trash Compactor",
        "Laboratories",
        "Playground",
        "Move Theater",
        "Factory",
        "Reactor",
    ];

    println!("--- Day {} {} {}---", args.day, titles[args.day], suffix);
    let result: Option<i64> = match args.day {
        1 => secret_entrance::get_password(&mut reader, part),
        2 => gift_shop::sum_invalid_ids(&mut reader, part),
        3 => lobby::max_voltage(&mut reader, part),
        4 => printing_department::count_rolls(&mut reader, part),
        5 => cafeteria::query_segments(&mut reader, part),
        6 => trash_compactor::computer_cephalopod_number(&mut reader, part),
        7 => laboratories::count_beams(&mut reader, part),
        8 => playground::main(&mut reader, part),
        9 => moive_theater::get_largest_rect(&mut reader, part),
        10 => factory::main(&mut reader, part),
        11 => reactor::find_path(&mut reader, part),

        _ => None,
    };

    match result {
        Some(value) => println!("The result is {value}"),
        None => println!("Please specify a legit dayN."),
    }

    Ok(())
}
