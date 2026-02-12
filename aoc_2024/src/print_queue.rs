use std::collections::{self, HashMap, VecDeque};

pub fn main<I>(lines: I, part: usize) -> Option<i64>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut iter = lines.into_iter().peekable();
    let mut graph = Vec::new();

    while let Some(line) = iter.peek() {
        if line.as_ref().is_empty() {
            iter.next();
            break;
        } else {
            graph.push(iter.next().unwrap().as_ref().to_string());
        }
    }
    // Build the graph
    let graph = build_graph(&graph);
    println!("graph={:?}", graph);
    let sorted = dfs(&graph);
    println!("sorted={:?}", sorted);
    let lut: HashMap<i32, usize> = sorted
        .iter()
        .enumerate()
        .map(|(index, &x)| (x, index))
        .collect();

    println!("lut={:?}", lut);
    let tests: Vec<String> = iter.map(|x| x.as_ref().to_string()).collect();
    let acc: i32 = tests
        .iter()
        .map(|test| {
            let data = test.split(",").map(|x| x.parse::<i32>().unwrap()).collect();
            println!("data={:?}", data);
            if is_monotone(&lut, &data) {
                data[data.len() / 2]
            } else {
                0
            }
        })
        .sum();
    Some(acc as i64)
}

fn build_graph(lines: &Vec<String>) -> HashMap<i32, Vec<i32>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in lines.iter() {
        let (start, end) = line.split_once("|").unwrap();
        let start = start.parse::<i32>().unwrap();
        let end = end.parse::<i32>().unwrap();

        match graph.get_mut(&start) {
            Some(v) => v.push(end),
            None => {
                let v = vec![end];
                graph.insert(start, v);
            }
        }
    }
    return graph;
}

enum State {
    Visiting,
    Visited,
}

fn do_dfs(
    graph: &HashMap<i32, Vec<i32>>,
    visited: &mut HashMap<i32, State>,
    v: i32,
    order: &mut VecDeque<i32>,
) -> bool {
    match visited.get(&v) {
        Some(state) => {
            if matches!(state, State::Visiting) {
                return false; // cycle detected
            } else {
                return true;
            }
        }
        None => {
            // Not visited
            visited.insert(v, State::Visiting);
            match graph.get(&v) {
                Some(children) => {
                    if children.iter().all(|&x| do_dfs(graph, visited, x, order)) {
                        visited.insert(v, State::Visited);
                        order.push_front(v);
                        true
                    } else {
                        println!("cycle detected!");
                        false
                    }
                }
                None => {
                    visited.insert(v, State::Visited);
                    order.push_front(v);
                    true
                }
            }
        }
    }
}

fn dfs(graph: &HashMap<i32, Vec<i32>>) -> VecDeque<i32> {
    let mut visited: HashMap<i32, State> = HashMap::new();
    let mut order: VecDeque<i32> = VecDeque::new();
    for v in graph.keys() {
        let _ = do_dfs(&graph, &mut visited, *v, &mut order);
    }
    return order;
}

fn is_monotone(lut: &HashMap<i32, usize>, data: &Vec<i32>) -> bool {
    let indexes: Vec<&usize> = data.into_iter().map(|&x| lut.get(&x).unwrap()).collect();
    // Verify v is monotone
    return indexes
        .iter()
        .zip(indexes.iter().skip(1))
        .map(|(x, y)| x < y)
        .all(|x| x);
}

#[cfg(test)]

mod tests {
    use super::*;

    struct TestContext {
        lines: Vec<String>,
    }

    fn setup() -> TestContext {
        TestContext {
            lines: "47|53
                    97|13
                    97|61
                    97|47
                    75|29
                    61|13
                    75|53
                    29|13
                    97|29
                    53|29
                    61|53
                    97|53
                    61|29
                    47|13
                    75|47
                    97|75
                    47|61
                    75|61
                    47|29
                    75|13
                    53|13"
                .split("\n")
                .filter(|x| !x.is_empty())
                .map(|x| x.trim().to_string())
                .collect(),
        }
    }

    #[test]
    fn test_day3_build_graph() {
        let ctx = setup();
        let graph = build_graph(&ctx.lines);
        println!("graph={:#?}", graph);
        assert_eq!(graph.get(&61), Some(&vec![13, 53, 29]));
    }

    #[test]
    fn test_day3_topological_sort() {
        let ctx = setup();
        let graph = build_graph(&ctx.lines);
        let order = dfs(&graph);
        assert_eq!(order, VecDeque::from([97, 75, 47, 61, 53, 29, 13]));
    }
}
