use std::cmp::Ordering;
use std::io::BufRead;
use std::{cmp::Reverse, collections::BinaryHeap};

fn max_n_numbers(line: &str, n: usize) -> i64 {
    // We maintain head and tail:
    // - head is a list for individual element
    // - the tail holds the position to include the remaining elements.
    //
    // In each round, we pick the max num, say n_i
    // - If i to the tail ge than required spots, add it to the head
    // - else update the tail
    let nums: Vec<i64> = line
        .chars()
        .map(|x| x.to_string())
        .map(|x| x.parse::<i64>().expect("failed to parse char"))
        .collect();

    let mut max_heap = BinaryHeap::new();
    for (index, num) in nums.iter().enumerate() {
        max_heap.push((num, Reverse(index)));
    }

    let mut heads: Vec<usize> = vec![];
    let mut tail = nums.len(); // the tail size is nums.len() - tail
    let mut pivot: usize;

    while (heads.len() + nums.len() - tail) < n {
        loop {
            let (_, index) = max_heap.pop().unwrap();
            if heads.last().is_none_or(|&x| index.0 > x) && index.0 < tail {
                pivot = index.0;
                break;
            }
        }

        match (heads.len() + nums.len() - pivot).cmp(&n) {
            Ordering::Greater => {
                // We might have room to pick a candidate between the index and tail
                heads.push(pivot);
            }
            Ordering::Less => {
                tail = pivot;
            }
            Ordering::Equal => {
                tail = pivot;
                break;
            }
        }
    }
    // Just return the heads and [index..]
    let mut result: Vec<i64> = heads.iter().map(|&x| nums[x]).collect();
    result.extend_from_slice(&nums[tail..]);
    result.iter().fold(0, |acc, &elem| acc * 10 + elem)
}

pub fn max_voltage<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut acc: i64 = 0;
    let n = match part {
        1 => 2,
        2 => 12,
        _ => 0,
    };

    for line_result in reader.lines() {
        let line = line_result.unwrap();
        acc += max_n_numbers(&line, n);
    }

    return acc.to_string();
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(batteries = {
        "987654321111111",
        "811111111111119",
        "234234234234278",
        "818181911112111"
    }, expected = {
        98,
        89,
        78,
        92
    })]
    fn test_2025d3_max_2_numbers(batteries: &str, expected: i64) {
        assert_eq!(max_n_numbers(batteries, 2), expected);
    }

    #[parameterized(batteries = {
        "987654321111111",
        "811111111111119",
        "234234234234278",
        "818181911112111"
    }, expected = {
        987654321111,
        811111111119,
        434234234278,
        888911112111
    })]
    fn test_2025d3_max_12_numbers(batteries: &str, expected: i64) {
        assert_eq!(max_n_numbers(batteries, 12), expected);
    }
}
