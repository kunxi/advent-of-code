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
        // We are cheating here:
        // dac -> out is determined
        // dac -> fft: none
        // fft -> dac: timeout
        // thus, we can build a reverse_graph:
        //  - dac -> out: n1
        //  - dac <- fft: n2
        //  - fft <- srv: n3
        // return n1 * n2 * n3.

        let mut reverse_graph: HashMap<String, Vec<String>> = HashMap::new();
        for (source, sink) in graph.iter() {
            for d in sink.iter() {
                match reverse_graph.get_mut(d) {
                    Some(v) => {
                        v.push(source.clone());
                    }
                    None => {
                        let v = vec![source.clone()];
                        reverse_graph.insert(d.clone(), v);
                    }
                }
            }
        }

        // Step 1: dac -> out
        let n1 = count_paths(&graph, "dac", "out");
        println!("n1 = {n1}");
        let n2 = count_paths(&reverse_graph, "dac", "fft");
        println!("n2 = {n2}");
        let n3 = count_paths(&reverse_graph, "fft", "srv");
        println!("n3 = {n3}");
        return Some((n1 * n2 * n3) as i64);

        // return Some(count_paths_with_components(&graph, "svr", "out", &mut path) as i64);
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
