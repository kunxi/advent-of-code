use env_logger;
use std::fs::File;
use std::io::{BufRead, BufReader, Result};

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
    // to faciliate the testing.
    //
    secret_entrance::get_password(&mut reader);

    Ok(())
}
