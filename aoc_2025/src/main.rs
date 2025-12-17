use env_logger;

pub mod secret_entrance;

fn main() {
    env_logger::init();
    secret_entrance::get_password();
}
