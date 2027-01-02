use regex::Regex;
use std::io::BufRead;

fn parse(input: &str) -> u32 {
    let pattern = "0123456789";
    let msb = input.chars().find(|&c| pattern.contains(c));
    let lsb = input.chars().rev().find(|&c| pattern.contains(c));
    match (msb, lsb) {
        (Some(m), Some(l)) => m.to_digit(10).unwrap() * 10 + l.to_digit(10).unwrap(),
        _ => 0,
    }
}

fn parse_with_name(input: &str) -> u32 {
    // Fine the digital 0-9 and also one to nine
    let pattern = "0123456789";
    let msp = input.chars().position(|c| pattern.contains(c));
    let lsp = input.chars().rev().position(|c| pattern.contains(c));

    // digit at nth element
    let nth = |n| {
        input
            .chars()
            .nth(n)
            .map(|c| c.to_digit(10))
            .flatten()
            .unwrap()
    };

    // map name -> digit
    fn name_to_digit(name: &str) -> u32 {
        match name {
            "one" => 1,
            "two" => 2,
            "three" => 3,
            "four" => 4,
            "five" => 5,
            "six" => 6,
            "seven" => 7,
            "eight" => 8,
            "nine" => 9,
            _ => panic!("bad data"),
        }
    }

    let re = Regex::new(r"(one|two|three|four|five|six|seven|eight|nine)").unwrap();
    let caps: Vec<_> = re.captures_iter(&input).collect();
    let first_match = caps.first().map(|cap| cap.get(0)).flatten();
    let last_match = caps.last().map(|cap| cap.get(0)).flatten();

    let msb = match (msp, first_match) {
        (Some(index), Some(_match)) => {
            if index < _match.start() {
                nth(index)
            } else {
                name_to_digit(_match.as_str())
            }
        }
        (Some(index), None) => nth(index),
        (None, Some(_match)) => name_to_digit(_match.as_str()),
        _ => 0,
    };

    let lsb = match (lsp, last_match) {
        (Some(rindex), Some(_match)) => {
            let index = input.len() - rindex - 1;
            if index > _match.start() {
                nth(index)
            } else {
                name_to_digit(_match.as_str())
            }
        }
        (Some(rindex), None) => nth(input.len() - rindex - 1),
        (None, Some(_match)) => name_to_digit(_match.as_str()),
        _ => 0,
    };

    msb * 10 + lsb
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    reader
        .lines()
        .map(|x| x.unwrap())
        .map(|x| {
            if part == 1 {
                parse(&x)
            } else {
                parse_with_name(&x)
            }
        })
        .sum::<u32>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use parameterized::parameterized;

    #[parameterized(input={
        "1abc2",
        "pqr3stu8vwx",
        "a1b2c3d4e5f",
        "treb7uchet",
    }, expected={
        12, 38, 15, 77
    })]
    fn test_2023d1p1_parse(input: &str, expected: u32) {
        assert_eq!(parse(&input), expected);
    }

    #[parameterized(input={
        "two1nine",
        "eightwothree",
        "abcone2threexyz",
        "xtwone3four",
        "4nineeightseven2",
        "zoneight234",
        "7pqrstsixteen",
    }, expected={
        29, 83, 13, 24, 42, 14, 76
    })]
    fn test_2023d1p2_parse_with_name(input: &str, expected: u32) {
        assert_eq!(parse_with_name(&input), expected);
    }

    #[parameterized(input={
        "46six2nin",
        "4eightwothree3twoxyz",
        "abcfouronthree2fiv",
        "xfourtwone3two",
    })]
    fn test_2023d1p2_fourtytwo(input: &str) {
        assert_eq!(parse_with_name(&input), 42);
    }

    #[parameterized(input={
        "76xkqjzqtwonfour",
        "sixthree8sixjxjqsjgjgp",
        "38bgcczgtninefivefive",
        "sixthree4eight",
        "nhp3zdc",
        "279four",
        "vzxf4tqrljgxmthreejcr",
        "bbm4twoeight8oneone3one",
        "nineninesix6nine",
        "fourseven5seveneightsvtkcjdrfour",
        "3mkmnpsix5ggfive7",
        "twotwoqbv5qrpnfl7seven8",
        "56snzkgsone2cxtpvvh",
        "threenine3",
        "9dd3twocnrfljs58",
        "mqtrqnrgrcxbvpgdsmsqhmxlxx4",
        "nine9mdxzlrbmrxceight94eight",
        "jtqsrmmbonentvmnxbdsseven4",
        "ninefive8fjnjj",
        "nine53",
        "33",
        "ftjhckeightfourvkbd3eight9",
        "rhpnppsfour7",
        "95ht1x",
    }, expected={
        74, 66, 35, 68, 33, 24, 43, 41, 99, 44, 37, 28, 52, 33, 98, 44, 98, 14,
        98, 93, 33, 89, 47, 91
    })]
    fn test_2023d1p2_prod(input: &str, expected: u32) {
        assert_eq!(parse_with_name(&input), expected);
    }

    #[test]
    fn test_spam() {
        let input = "nineninesix6nine";
        assert_eq!(parse_with_name(&input), 99);
    }
}
