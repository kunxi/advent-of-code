use std::env;

pub mod secret_entrance;

fn main() {
    let cwd = env::current_dir().unwrap();
    println!("Current working directory: {}", cwd.display());
    secret_entrance::get_password();
}
