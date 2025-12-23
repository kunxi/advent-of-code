use std::collections::{HashMap, HashSet};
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
    if part == 1 {
        return Some(count_paths(&graph, "you", "out") as i64);
    } else {
        let mut path = vec![];
        return Some(count_paths_with_components(&graph, "svr", "out", &mut path) as i64);
    }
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

fn count_paths_with_components(
    graph: &HashMap<String, Vec<String>>,
    start: &str,
    end: &str,
    path: &mut Vec<String>,
) -> usize {
    // The path should include fft and dac
    if start == end {
        return if path.contains(&"dac".to_string()) || path.contains(&"fft".to_string()) {
            1
        } else {
            0
        };
    }

    // Detect cycle!
    if path.contains(&start.to_string()) {
        return 0;
    }

    path.push(start.to_string());

    match graph.get(start) {
        Some(vertices) => vertices
            .iter()
            .map(|v| {
                let mut new_path = path.clone();
                return count_paths_with_components(graph, v, end, &mut new_path);
            })
            .sum(),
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

    #[test]
    fn test_day11p2() {
        let data = include_str!("tests/fixtures/day11p2.txt");
        let mut reader: BufReader<Cursor<&str>> = BufReader::new(Cursor::new(data));
        assert_eq!(find_path(&mut reader, 2).unwrap(), 2);
    }
}
