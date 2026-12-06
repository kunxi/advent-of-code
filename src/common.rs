use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

pub fn load_fixture(path: &str) -> BufReader<File> {
    let mut full_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    full_path.push(path);
    let file = File::open(full_path).unwrap();
    BufReader::new(file)
}
