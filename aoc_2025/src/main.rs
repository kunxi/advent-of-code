use env_logger;
use std::env;
use std::path::Path;

pub mod secret_entrance;

fn main() {
    env_logger::init();
    let args: Vec<String> = env::args().collect();

    match args[1].as_str() {
        "day1" => match args.get(2) {
            Some(element) => {
                let file_path = Path::new(&element);
                secret_entrance::get_password(file_path);
            }
            None => println!("Please specify the data file."),
        },
        _ => println!("Please specify the dayN and data file."),
    }
}
