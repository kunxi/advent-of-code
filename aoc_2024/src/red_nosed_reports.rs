use counter::Counter;
use std::cmp::Ordering;

pub fn main<I>(lines: I, part: usize) -> Option<i64>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let strict = part == 1;
    Some(
        lines
            .into_iter()
            .map(|l| is_levels_safe(l.as_ref(), strict) as i64)
            .sum(),
    )
}

fn is_levels_safe(level: &str, strict: bool) -> bool {
    let data: Vec<i32> = level
        .split_whitespace()
        .map(|x| x.parse::<i32>().unwrap())
        .collect();

    let (v1, v2): (Vec<Ordering>, Vec<bool>) = data
        .iter()
        .zip(data.iter().skip(1))
        .map(|(&x, &y)| {
            let diff = (x - y).abs();
            (x.cmp(&y), diff <= 3 && diff >= 1)
        })
        .unzip();

    let first = v1[0]; // the Ordering::Equal is covered by v2 check.
    if strict {
        v1.iter().all(|&it| it == first) && v2.iter().all(|&it| it)
    } else {
        // Assueme we have more than 3 elements, sample  v1[0..=2].
        let v1_sample = v1[0..=2].iter().collect::<Counter<_>>();
        let expected = v1_sample.most_common_ordered()[0].0;
        let v1_result = v1.iter().filter(|&it| it == expected).count();

        let v2_result = v2.iter().filter(|&it| *it).count();

        if v1_result == v1.len() && v2_result == v2.len() {
            return true;
        } else if v1_result < v1.len() - 1 || v2_result < v2.len() - 1 {
            return false;
        } else {
            return true;
        }
    }
}

#[cfg(test)]

mod tess {
    use parameterized::parameterized;

    use crate::red_nosed_reports::is_levels_safe;

    #[parameterized(level = {
        "7 6 4 2 1",
        "1 2 7 8 9",
        "9 7 6 2 1",
        "1 3 2 4 5",
        "8 6 4 4 1",
        "1 3 6 7 9",
    }, expected = {
        true,
        false,
        false,
        false,
        false,
        true
    })]
    fn test_day2(level: &str, expected: bool) {
        assert_eq!(is_levels_safe(level, false), expected)
    }

    #[parameterized(level = {
        "7 6 4 2 1",
        "1 2 7 8 9",
        "9 7 6 2 1",
        "1 3 2 4 5",
        "8 6 4 4 1",
        "1 3 6 7 9",
    }, expected = {
        true,
        false,
        false,
        true,
        true,
        true
    })]
    fn test_day2_p2(level: &str, expected: bool) {
        assert_eq!(is_levels_safe(level, true), expected)
    }
}
