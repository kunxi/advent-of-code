use std::{collections::HashSet, io::BufRead};

fn is_ok(n: i32, sign: i32) -> bool {
    (1..=3).contains(&n.abs()) && n.signum() == sign
}

fn is_safe(numbers: &Vec<i32>) -> bool {
    // the numbers is safe if monotonic and diff of 1 to 3 for adjacent numbers.
    let diffs: Vec<_> = numbers
        .iter()
        .zip(numbers[1..].iter())
        .map(|(x, y)| x - y)
        .collect();

    diffs.iter().all(|&x| (1..=3).contains(&x.abs()))
        && (diffs.iter().all(|&x| x > 0) || diffs.iter().all(|&x| x < 0))
}

fn is_safe_with_dampener(numbers: &Vec<i32>) -> bool {
    if is_safe(numbers) {
        return true;
    }

    let diffs: Vec<_> = numbers
        .iter()
        .zip(numbers[1..].iter())
        .map(|(x, y)| x - y)
        .collect();

    let mut offenders: HashSet<(usize, &i32)> = diffs
        .iter()
        .enumerate()
        .filter(|&(_, &x)| !(1..=3).contains(&x.abs()))
        .collect();

    let (positive, negative): (Vec<_>, Vec<_>) =
        diffs.iter().enumerate().partition(|&(_, &n)| n > 0);

    let sign: i32 = if positive.len() > negative.len() {
        1
    } else {
        -1
    };
    offenders.extend(if positive.len() > negative.len() {
        negative
    } else {
        positive
    });

    // Decision tree starts from here

    // Have more than 2 offenders, not safe
    if offenders.len() > 2 {
        return false;
    }

    // If the two offenders are adjacent, maybe safe
    if offenders.len() == 2 {
        let mut iter = offenders.iter();
        let (a, b) = (iter.next().unwrap(), iter.next().unwrap());
        if a.0.abs_diff(b.0) == 1 && is_ok(a.1 + b.1, sign) {
            return true;
        } else {
            return false;
        }
    }

    // One offender
    let (index, diff) = offenders.into_iter().next().unwrap();
    // The offender is the first or last, safe
    if index == 0 || index == diffs.len() - 1 {
        return true;
    }

    // Remove the offender, so the diff combines with the next element
    is_ok(diff + diffs[index + 1], sign) || is_ok(diff + diffs[index - 1], sign)
}

fn _is_safe_silly(numbers: &Vec<i32>) -> bool {
    // Brutal force to enumerate the sub-array of numbers.
    (0..numbers.len())
        .map(|remove_idx| {
            let new_v = [&numbers[..remove_idx], &numbers[remove_idx + 1..]].concat();
            is_safe(&new_v)
        })
        .reduce(|acc, x| acc || x)
        .unwrap()
}

fn _is_safe_checked(numbers: &Vec<i32>) -> bool {
    if _is_safe_silly(&numbers) != is_safe_with_dampener(&numbers) {
        panic!("Found: numbers={numbers:?}");
    }
    false
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let predict = if part == 1 {
        is_safe
    } else {
        is_safe_with_dampener
    };
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| {
            x.split_whitespace()
                .map(|x| x.parse::<i32>().expect("Not an integer"))
                .collect::<Vec<_>>()
        })
        .map(|x| if predict(&x) { 1 } else { 0 })
        .sum::<i32>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;
    use parameterized::parameterized;

    #[parameterized(input={
        vec![7, 6, 4, 2, 1],
        vec![1, 2, 7, 8, 9],
        vec![9, 7, 6, 2, 1],
        vec![1, 3, 2, 4, 5],
        vec![8, 6, 4, 4, 1],
        vec![1, 3, 6, 7, 9]
    }, expected={true, false, false, false, false, true})]
    fn test_2024d2_is_safe(input: Vec<i32>, expected: bool) {
        assert_eq!(is_safe(&input), expected);
    }

    #[parameterized(input={
        vec![7, 6, 4, 2, 1],
        vec![1, 2, 7, 8, 9],
        vec![9, 7, 6, 2, 1],
        vec![1, 3, 2, 4, 5],
        vec![8, 6, 4, 4, 1],
        vec![1, 3, 6, 7, 9],
        vec![9, 7, 6, 5, 7, 3],
        vec![35, 37, 38, 39, 37, 41],
        vec![26, 28, 31, 34, 33, 34],
        vec![21, 22, 23, 21, 21],
    }, expected={true, false, false, true, true, true, true, true, true, false})]
    fn test_2024d2_is_safe_with_dampener(input: Vec<i32>, expected: bool) {
        assert_eq!(is_safe_with_dampener(&input), expected);
    }
}
