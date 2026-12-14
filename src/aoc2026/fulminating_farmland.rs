use std::collections::HashMap;
use std::io::{BufRead, Read};

pub fn walk<R: BufRead>(reader: &mut R, part: usize) -> String {
    let char_iter = Read::bytes(reader).map(|b| b.map(|byte| byte as char));
    // The robot use roygbv, we rotate it so r is the maximum value.
    let waypoint: HashMap<char, i64> =
        HashMap::from([('o', 0), ('y', 1), ('g', 2), ('b', 3), ('v', 4), ('r', 5)]);

    if part == 1 {
        let mut cursor = 5;
        let distance = char_iter.fold(0, |acc, x| match waypoint.get(&x.unwrap()) {
            Some(&next) => {
                if next == cursor {
                    return acc + 6;
                } else {
                    let dist = (next - cursor + 6) % 6;
                    cursor = next;
                    return acc + dist;
                }
            }
            None => acc,
        });
        return format!("{}", distance);
    } else {
        let mut counter: HashMap<char, i64> = HashMap::new();
        char_iter.map(|x| x.unwrap()).for_each(|x| {
            counter.entry(x).and_modify(|c| *c += 1).or_insert(1);
        });
        let mut cursor = 5;
        let distance = "oygbvr"
            .chars()
            .rev()
            .fold(0, |acc, x| match counter.get(&x) {
                Some(&count) => {
                    let next = waypoint[&x];
                    if next == cursor {
                        return acc + count * 6;
                    } else {
                        let val = acc + (count - 1) * 6 + (next - cursor + 6) % 6;
                        cursor = next;
                        return val;
                    }
                }
                None => acc,
            });
        return format!("{}", distance);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;
    use std::io::BufReader;

    #[parameterized(input = {
        "roygbv",
        "vbgyor",
        "vvvvvv",
    }, expected = {
        "11", "30", "35"
    })]
    fn test_2026d2p1(input: &str, expected: &str) {
        assert_eq!(walk(&mut BufReader::new(input.as_bytes()), 1), expected);
    }

    #[parameterized(input = {
        "vrvbvg",
        "groovyyoyo",
        "roygbvroygbvroygbv",
    }, expected = {
        "33", "55", "103"
    })]
    fn test_2026d2p2(input: &str, expected: &str) {
        assert_eq!(walk(&mut BufReader::new(input.as_bytes()), 2), expected);
    }
}
