use argh::FromArgs;
use env_logger;
use std::fs::File;
use std::io::{BufReader, Result};

mod aoc2023;
mod aoc2024;
mod aoc2025;
mod aoc2026;
#[cfg(test)]
mod common;

#[derive(FromArgs)]
/// Solve the puzzle!
struct Args {
    /// the puzzle of dayN
    #[argh(option, short = 'd')]
    day: usize,

    /// the puzzle year (defaults to the YEAR environment variable)
    #[argh(option, short = 'y')]
    year: Option<String>,

    #[argh(positional)]
    filename: String,

    /// an optional part for multi-part day
    #[argh(option, short = 'p')]
    part: Option<usize>,
}

fn main() -> Result<()> {
    env_logger::init();

    let args: Args = argh::from_env();
    let year = args
        .year
        .or_else(|| std::env::var("YEAR").ok())
        .expect("specify the year with -y or the YEAR environment variable")
        .parse::<usize>()
        .expect("year must be a valid usize");
    let file = File::open(args.filename)?;
    let mut reader = BufReader::new(file);

    // All dayN implementation accepts a file, and uses BufReader
    // to facilitate the testing.
    let (part, suffix) = match args.part {
        Some(value) => (value, format!("Part {} ", value)),
        None => (1, "Part 1 ".to_string()),
    };

    let (title, solver): (&str, fn(&mut BufReader<File>, usize) -> String) = match (year, args.day)
    {
        // 2023
        (2023, 1) => ("Trebuchet?!", aoc2023::trebuchet::main),
        (2023, 2) => ("Cube Conundrum", aoc2023::cube_conundrum::main),

        // 2024
        (2024, 1) => ("Historian Hysteria", aoc2024::historian_hysteria::main),
        (2024, 2) => ("Red-Nosed Reports", aoc2024::red_nosed_reports::main),
        (2024, 3) => ("Mull it over", aoc2024::mull_it_over::main),
        (2024, 4) => ("Ceres Search", aoc2024::ceres_search::main),
        (2024, 6) => ("Guard Gallivant", aoc2024::guard_gallivant::main),
        (2024, 7) => ("Bridge Repair", aoc2024::bridge_repair::main),
        (2024, 9) => ("Disk Fragmenter", aoc2024::disk_fragmenter::main),
        (2024, 10) => ("Hoof It", aoc2024::hoof_it::main),
        (2024, 11) => ("Plutonian Pebbles", aoc2024::plutonian_pebbles::main),
        (2024, 13) => ("Claw Contraption", aoc2024::claw_contraption::main),
        (2024, 14) => ("Restroom Redoubt", aoc2024::restroom_redoubt::main),
        (2024, 17) => (
            "Chronospatial Computer",
            aoc2024::chronospatial_computer::main,
        ),
        (2024, 18) => ("RAM Run", aoc2024::ram_run::main),
        (2024, 19) => ("Linen Layout", aoc2024::linear_layout::main),
        (2024, 24) => ("Crossed Wires", aoc2024::crossed_wires::main),

        // 2025
        (2025, 1) => ("Secret Entrance", aoc2025::secret_entrance::get_password),
        (2025, 2) => ("Gift Shop", aoc2025::gift_shop::sum_invalid_ids),
        (2025, 3) => ("Lobby", aoc2025::lobby::max_voltage),
        (2025, 4) => (
            "Printing Department",
            aoc2025::printing_department::count_rolls,
        ),
        (2025, 5) => ("Cafeteria", aoc2025::cafeteria::query_segments),
        (2025, 6) => (
            "Trash Compactor",
            aoc2025::trash_compactor::computer_cephalopod_number,
        ),
        (2025, 7) => ("Laboratories", aoc2025::laboratories::count_beams),
        (2025, 8) => ("Playground", aoc2025::playground::main),
        (2025, 9) => ("Move Theater", aoc2025::moive_theater::get_largest_rect),
        (2025, 10) => ("Factory", aoc2025::factory::main),
        (2025, 11) => ("Reactor", aoc2025::reactor::find_path),
        // 2026
        (2026, 1) => ("Dusty Shed", aoc2026::dusty_shed::k_common_product),
        (2026, 2) => ("Fulminating Farmland", aoc2026::fulminating_farmland::walk),
        (2026, 3) => ("Foggy Forest", aoc2026::foggy_forest::count),
        (2026, 4) => ("Perilous Pier", aoc2026::perilous_pier::print),
        (2026, 5) => ("Rhythmic Factory", aoc2026::rhythmic_factory::numbers),
        (2026, 6) => ("Obscured Airfield", aoc2026::obscured_airfield::center),
        (2026, 7) => ("Lava Flows", aoc2026::lava_flows::find_shovel),
        (2026, 8) => ("Word Pass", aoc2026::word_pass::main),
        (2026, 9) => ("Peaceful Parlor", aoc2026::peaceful_parlor::print),
        (2026, 10) => ("Icy Expanse", aoc2026::icy_expanse::main),
        (2026, 11) => ("Sprawling Warehouse", aoc2026::sprawling_warehouse::calc),

        _ => {
            println!("Please specify a legit dayN.");
            return Ok(());
        }
    };

    println!("--- Day {} {} {}---", args.day, title, suffix);
    let result = solver(&mut reader, part);
    println!("The result is {result}");

    Ok(())
}
