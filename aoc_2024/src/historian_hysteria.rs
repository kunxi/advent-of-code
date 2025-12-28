use counter::Counter;

pub fn main<I>(lines: I, part: usize) -> Option<i64>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut left = vec![];
    let mut right = vec![];

    for line in lines {
        let data: Vec<&str> = line.as_ref().split_whitespace().collect();
        left.push(data[0].parse::<i64>().unwrap());
        right.push(data[1].parse::<i64>().unwrap());
    }

    if part == 1 {
        left.sort();
        right.sort();

        Some(
            left.iter()
                .zip(right.iter())
                .map(|(&x, &y)| (y - x).abs())
                .sum(),
        )
    } else {
        // part 2
        let counter = right.iter().collect::<Counter<_>>();
        Some(left.iter().map(|&x| x * counter[&x] as i64).sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestContext {
        lines: Vec<String>,
    }

    fn setup() -> TestContext {
        TestContext {
            lines: "
                    3   4
                    4   3
                    2   5
                    1   3
                    3   9
                    3   3"
                .split("\n")
                .filter(|x| !x.is_empty())
                .map(|x| x.trim().to_string())
                .collect(),
        }
    }

    #[test]
    fn test_day1() {
        let ctx = setup();
        assert_eq!(main(ctx.lines.iter(), 1), Some(11));
    }

    #[test]
    fn test_day1_part2() {
        let ctx = setup();
        assert_eq!(main(ctx.lines.iter(), 2), Some(31));
    }
}
