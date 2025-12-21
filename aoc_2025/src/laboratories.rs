use std::collections::HashSet;
use std::io::BufRead;

pub fn count_beams<R: BufRead>(reader: &mut R) -> Option<i64> {
    let mut line_iter = reader.lines().map(|l| l.unwrap());

    // Read the first line to bootstrap the beam
    let mut beams = HashSet::new();
    line_iter
        .next()
        .unwrap()
        .char_indices()
        .for_each(|(index, c)| {
            if c == 'S' {
                beams.insert(index);
            }
        });

    // Iterate the remaining lines
    let mut acc: i64 = 0;
    for line in line_iter {
        line.char_indices().for_each(|(index, c)| {
            if c == '^' && beams.contains(&index) {
                // corner case
                if index - 1 > 0 {
                    beams.insert(index - 1);
                }
                if index + 1 < line.len() {
                    beams.insert(index + 1);
                }

                acc += 1;
                beams.remove(&index);
            }
        });
    }
    Some(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::BufReader;
    use std::path::PathBuf;

    #[test]
    fn test_count_beams() {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("src/tests/fixtures/day7.txt");

        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        assert_eq!(count_beams(&mut reader), Some(21));
    }
}
