use std::collections::HashMap;
use std::io::BufRead;

pub fn find_path<R: BufRead>(reader: &mut R, part: usize) -> Option<i64> {
    // load the data
    let mut graph = HashMap::new();
    let lines = reader.lines().map(|l| l.unwrap());
    for line in lines {
        let (source, rem) = line.split_once(":").unwrap();
        let targets = rem.split_whitespace().map(|x| x.to_string()).collect();
        graph.insert(source.to_string(), targets);
    }
    return Some(count_paths(&graph, "you", "out") as i64);
}

fn count_paths(graph: &HashMap<String, Vec<String>>, start: &str, end: &str) -> usize {
    if start == end {
        // found!
        return 1;
    }

    match graph.get(start) {
        Some(vertices) => vertices.iter().map(|v| count_paths(graph, v, end)).sum(),
        None => return 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};

    #[test]
    fn test_day11() {
        let data = include_str!("tests/fixtures/day11.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(find_path(&mut reader, 1).unwrap(), 5);
    }
}
