use env_logger;
use std::fs::File;
use std::io::{BufReader, Result};

pub mod gift_shop;
pub mod lobby;
pub mod secret_entrance;

use argh::FromArgs;

#[derive(FromArgs)]
/// Solve the puzzle!
struct Args {
    #[argh(positional)]
    day: String,

    #[argh(positional)]
    filename: String,
}

fn main() -> Result<()> {
    env_logger::init();

    let args: Args = argh::from_env();
    let file = File::open(args.filename)?;
    let mut reader = BufReader::new(file);

    // All dayN implementation accepts a file, and uses BufReader
    // to facilitate the testing.
    match args.day.as_str() {
        "day1" => {
            secret_entrance::get_password(&mut reader);
        }
        "day2" => {
            gift_shop::sum_invalid_ids(&mut reader);
        }

        "day2.5" => {
            gift_shop::sum_invalid_ids_part2(&mut reader);
        }
        "day3" => {
            lobby::max_voltage(&mut reader);
        }

        "day3.5" => {
            lobby::max_voltage_part2(&mut reader);
        }
        _ => {
            println!("Please specify a legit dayN.")
        }
    }

    Ok(())
}
