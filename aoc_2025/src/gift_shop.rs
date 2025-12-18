use std::io::BufRead;

fn split_number(num: &str) -> (i32, i32) {
    let (msb, lsb) = num.split_at(num.len() / 2);
    return (
        msb.parse::<i32>().expect("Failed to parse msb"),
        lsb.parse::<i32>().expect("Failed to parse lsb"),
    );
}

fn find_invalid_ids(min: &str, max: &str) -> Vec<i32> {
    // min <= max
    let mut acc = vec![];

    match (min.len() % 2, max.len() % 2) {
        (0, 0) => {
            let expo: u32 = (min.len() / 2) as u32;
            let factor = 10u32.pow(expo as u32) as i32;
            let (min_msb, min_lsb) = split_number(min);
            let (max_msb, max_lsb) = split_number(max);
            for x in min_msb..=max_msb {
                if x == min_msb {
                    if x == max_msb {
                        if max_lsb >= x && x >= min_lsb {
                            acc.push(x);
                        }
                    } else {
                        // x < max_msb
                        acc.push(x)
                    }
                } else if x < max_msb {
                    acc.push(x)
                } else {
                    // x == max_msb
                    if x <= max_lsb {
                        acc.push(x)
                    }
                }
            }
            return acc.iter().map(|&x| x * factor + x).collect();
        }
        (0, 1) => {
            let size = min.len();
            find_invalid_ids(min, &("9".repeat(size)))
        }
        (1, 0) => {
            let size = max.len();
            find_invalid_ids(&("0".repeat(size)), max)
        }
        (1, 1) => vec![],
        _ => vec![],
    }
}

pub fn find_invalid_ids2<R: BufRead>(reader: &mut R) -> Option<i32> {
    for line_result in reader.lines() {
        let line = line_result.unwrap();
        for range in line.trim_end().split(',') {
            let parts: Option<(&str, &str)> = range.split_once('-');
            match parts {
                Some((before, after)) => {
                    println!("Before: {}", before);
                    println!("After: {}", after);
                }
                None => {}
            }
        }
    }
    return Some(0);
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor};
    use test_log::test;

    use crate::gift_shop::find_invalid_ids;

    #[test]
    fn test_day2() {
        assert_eq!(find_invalid_ids("11", "22"), vec![11, 22]);
        assert_eq!(find_invalid_ids("95", "115"), vec![99]);
    }
}
