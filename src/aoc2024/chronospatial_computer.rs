use itertools::Itertools;
use log::debug;
use std::io::BufRead;

fn combo(val: u32, a: u32, b: u32, c: u32) -> u32 {
    match val {
        x if (0..=3).contains(&val) => x,
        4 => a,
        5 => b,
        6 => c,
        _ => panic!("unknown combo value"),
    }
}

fn compute(input: &str, mut a: u32, mut b: u32, mut c: u32) -> (String, u32, u32, u32) {
    let tokens: Vec<&str> = input.split(',').collect();
    let program: Vec<(usize, &[&str])> = tokens.chunks(2).enumerate().collect();
    debug!("program={program:?}, a={a}, b={b}, c={c}");

    let mut pc: usize = 0;
    let mut stdout: Vec<u32> = Vec::new();

    while pc < program.len() {
        let (_, pair) = program[pc];
        debug!("a={a} b={b} c={c} pc={pc} pair={pair:?}, stdout={stdout:?}");
        let (op, op2) = (pair[0], pair[1]);
        let operand = op2.parse::<u32>().expect("not an integer");
        match op {
            "0" => {
                // adv
                a = a / 2u32.pow(combo(operand, a, b, c));
            }
            "1" => {
                // bxl
                b = b ^ operand;
            }
            "2" => {
                // bst
                b = combo(operand, a, b, c) % 8;
            }
            "3" => {
                if a > 0 {
                    pc = usize::try_from(operand / 2).unwrap();
                    continue;
                }
            }
            "4" => {
                // bxc
                b = b ^ c;
            }
            "5" => {
                // out
                stdout.push(combo(operand, a, b, c) % 8);
            }
            "6" => {
                // bdv
                b = a / 2u32.pow(combo(operand, a, b, c));
            }
            "7" => {
                // bdv
                c = a / 2u32.pow(combo(operand, a, b, c));
            }
            _ => panic!("illegal op"),
        }
        pc += 1;
    }
    (stdout.iter().map(|x| x.to_string()).join(","), a, b, c)
}

fn retro(input: &str, mut a: u32, mut b: u32, mut c: u32) -> u32 {
    // Retrofit the register A to output the program.
    let tokens: Vec<&str> = input.split(',').collect();
    let program: Vec<(usize, &[&str])> = tokens.chunks(2).enumerate().collect();
    debug!("program={program:?}, a={a}, b={b}, c={c}");
    // We only support one out, jnz operation in the program.
}

pub fn main<R: BufRead>(reader: &mut R, part: usize) -> String {
    let mut a = 0;
    let mut b = 0;
    let mut c = 0;
    let mut program: String = String::new();
    for line_result in reader.lines() {
        let line = line_result.unwrap();
        match line {
            s if line.starts_with("Register A:") => a = s[12..].parse::<u32>().expect("a u32"),
            s if line.starts_with("Register B:") => b = s[12..].parse::<u32>().expect("a u32"),
            s if line.starts_with("Register C:") => c = s[12..].parse::<u32>().expect("a u32"),
            s if line.starts_with("Program:") => program = s[9..].to_string(),
            _ => {}
        }
    }
    let (stdout, _a, _b, _c) = compute(&program, a, b, c);
    stdout
}

#[cfg(test)]
mod tests {
    use super::*;
    use env_logger;
    use parameterized::parameterized;

    #[parameterized(input={
        ("0,1,5,4,3,0", 729, 0, 0),
        ("5,0,5,1,5,4", 10, 0, 0),
        ("0,1,5,4,3,0", 2024, 0, 0)
    }, expected={
       "4,6,3,5,6,3,5,2,1,0",
       "0,1,2",
       "4,2,5,6,7,7,7,7,3,1,0"
    })]
    fn test_2024d17_compute(input: (&str, u32, u32, u32), expected: &str) {
        let (program, a, b, c) = input;
        let (stdout, _a, _b, _c) = compute(program, a, b, c);
        assert_eq!(stdout, expected);
    }

    #[parameterized(input={
       ("2,6", 0, 0, 9),
       ("0,1,5,4,3,0", 2024, 0, 0),
       ("1,7", 0, 29, 0),
       ("4,0", 0, 2024, 43690),
    }, expected={
        ("", 0, 1, 9),
        ("4,2,5,6,7,7,7,7,3,1,0", 0, 0, 0),
        ("", 0, 26, 0),
        ("", 0, 44354, 43690),
    })]
    fn test_2024d17_compute2(input: (&str, u32, u32, u32), expected: (&str, u32, u32, u32)) {
        let (program, a, b, c) = input;
        let (es, ea, eb, ec) = expected;
        let (stdout, a2, b2, c2) = compute(program, a, b, c);
        assert_eq!(stdout, es);
        assert_eq!(a2, ea);
        assert_eq!(b2, eb);
        assert_eq!(c2, ec);
    }

    #[test]
    fn test_2024d17p2() {
        env_logger::init();
        assert_eq!(retro("0,3,5,4,3,0", 2024, 0, 0), 117440);
    }
}
