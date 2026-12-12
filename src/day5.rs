use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::combinator::eof;
use nom::{IResult, Parser};
use std::collections::HashSet;

const MAX_APPLY_VAL: u64 = 10_000;

const FIXED_INPUT: &str = include_str!("input_5.txt");

pub fn day_5a() -> String {
    day_5a_with_input(FIXED_INPUT).to_string()
}

fn day_5a_with_input(input: &str) -> u64 {
    let operations = parse_operations(input);
    iterate_with_bound(&operations, Some(3))
}

pub fn day_5b() -> String {
    day_5b_with_input(FIXED_INPUT).to_string()
}

fn day_5b_with_input(input: &str) -> u64 {
    let operations = parse_operations(input);
    iterate_with_bound(&operations, None)
}

fn iterate_with_bound(operations: &[Operation], max_iters: Option<u64>) -> u64 {
    let mut seen: HashSet<u64> = HashSet::new();
    seen.insert(0);

    let mut queue = vec![0];
    let mut next_queue = vec![];

    let iter_range = match max_iters {
        // because of the cap, we will always finish before this
        None => 0..MAX_APPLY_VAL,
        Some(num) => 0..num,
    };

    for _iter in iter_range {
        if queue.is_empty() {
            break;
        }

        while let Some(s) = queue.pop() {
            for o in operations.iter().copied() {
                let a = apply(s, o);
                if seen.insert(a) {
                    next_queue.push(a);
                }
            }
        }

        std::mem::swap(&mut queue, &mut next_queue);
    }

    let mut seen: Vec<u64> = seen.into_iter().collect();
    seen.sort();

    let mut total = 0;
    for s in seen {
        total += s;
    }

    total
}

fn parse_operations(input: &str) -> Vec<Operation> {
    input
        .split_ascii_whitespace()
        .map(parse_operation)
        .collect()
}

fn parse_operation(token: &str) -> Operation {
    fn parse_digit_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[")(i)?;
        let (i, digits) = digit1(i)?;
        let (i, _) = tag("]")(i)?;
        let num: u8 = digits.parse().unwrap();
        Ok((i, Operation::Digit(num)))
    }

    fn parse_mult_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[*")(i)?;
        let (i, digits) = digit1(i)?;
        let (i, _) = tag("]")(i)?;
        let num: u8 = digits.parse().unwrap();
        Ok((i, Operation::Mult(num)))
    }

    fn parse_div_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[/")(i)?;
        let (i, digits) = digit1(i)?;
        let (i, _) = tag("]")(i)?;
        let num: u8 = digits.parse().unwrap();
        Ok((i, Operation::Divide(num)))
    }

    fn parse_rep_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[")(i)?;
        let (i, num_a) = digit1(i)?;
        let (i, _) = tag("->")(i)?;
        let (i, num_b) = digit1(i)?;
        let (i, _) = tag("]")(i)?;
        let num_a: u8 = num_a.parse().unwrap();
        let num_b: u8 = num_b.parse().unwrap();
        Ok((
            i,
            Operation::Replace {
                from: num_a,
                to: num_b,
            },
        ))
    }

    fn parse_octal_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[oct]")(i)?;
        Ok((i, Operation::Octal))
    }

    fn parse_backspace_op(i: &str) -> IResult<&str, Operation> {
        let (i, _) = tag("[bksp]")(i)?;
        Ok((i, Operation::Backspace))
    }

    fn parse_operation(i: &str) -> IResult<&str, Operation> {
        let (i, op) = alt((
            parse_digit_op,
            parse_mult_op,
            parse_div_op,
            parse_rep_op,
            parse_octal_op,
            parse_backspace_op,
        ))
        .parse(i)?;
        let (_, _) = eof(i)?;

        Ok(("", op))
    }

    parse_operation(token).unwrap().1
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Copy, Clone, Debug)]
enum Operation {
    Digit(u8),
    Mult(u8),
    Divide(u8),
    Replace { from: u8, to: u8 },
    Octal,
    Backspace,
}

fn apply(num: u64, op: Operation) -> u64 {
    let out = match op {
        Operation::Backspace => num / 10,
        Operation::Digit(digit) => (num * 10) + (digit as u64),
        Operation::Mult(amt) => num * (amt as u64),
        Operation::Divide(amt) => num / (amt as u64),
        Operation::Replace { from, to } => replace(num, from, to),
        Operation::Octal => to_octal(num),
    };
    if out >= MAX_APPLY_VAL { num } else { out }
}

fn to_octal(mut num: u64) -> u64 {
    let mut next_ten_pow = 1;
    let mut out = 0;

    while num > 0 {
        let rem = num % 8;
        out += rem * next_ten_pow;

        num /= 8;
        next_ten_pow *= 10;
    }

    out
}

fn replace(mut num: u64, from_digit: u8, to_digit: u8) -> u64 {
    if num == 0 {
        return if from_digit == 0 { to_digit as u64 } else { 0 };
    }

    let mut next_ten_pow = 1;
    let mut out = 0;

    while num > 0 {
        let mut rem = num % 10;
        if rem == from_digit as u64 {
            rem = to_digit as u64;
        }

        out += rem * next_ten_pow;

        num /= 10;
        next_ten_pow *= 10;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::{Operation, parse_operations};

    #[test]
    fn parser_test() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let actual = parse_operations(input);
        let expected = vec![
            Operation::Digit(9),
            Operation::Mult(9),
            Operation::Divide(2),
            Operation::Replace { from: 1, to: 9 },
            Operation::Octal,
            Operation::Backspace,
        ];

        assert_eq!(expected, actual);
    }

    #[test]
    fn octal_test() {
        assert_eq!(super::to_octal(123), 173);
        assert_eq!(super::to_octal(173), 255);
    }

    #[test]
    fn replace_test() {
        assert_eq!(super::replace(0, 0, 7), 7);

        assert_eq!(super::replace(808, 8, 2), 202);
        assert_eq!(super::replace(312, 3, 2), 212);
        assert_eq!(super::replace(808, 0, 2), 828);
    }

    #[test]
    fn div_test() {
        assert_eq!(super::apply(12, Operation::Divide(2)), 6);
        assert_eq!(super::apply(11, Operation::Divide(2)), 5);
        assert_eq!(super::apply(10, Operation::Divide(2)), 5);
        assert_eq!(super::apply(9, Operation::Divide(2)), 4);
        assert_eq!(super::apply(8, Operation::Divide(2)), 4);

        assert_eq!(super::apply(8, Operation::Divide(7)), 1);
        assert_eq!(super::apply(14, Operation::Divide(7)), 2);
    }

    #[test]
    fn mul_test() {
        assert_eq!(super::apply(12, Operation::Mult(2)), 24);
        assert_eq!(super::apply(11, Operation::Mult(2)), 22);
        assert_eq!(super::apply(10, Operation::Mult(2)), 20);
        assert_eq!(super::apply(9, Operation::Mult(2)), 18);
        assert_eq!(super::apply(8, Operation::Mult(2)), 16);

        assert_eq!(super::apply(8, Operation::Mult(7)), 56);
        assert_eq!(super::apply(14, Operation::Mult(7)), 14 * 7);
    }

    #[test]
    fn sample_5a_test() {
        assert_eq!(
            4268,
            super::day_5a_with_input("[9] [*9] [/2] [1->9] [oct] [bksp]")
        );
    }

    #[test]
    fn sample_5b_test() {
        assert_eq!(
            35332647,
            super::day_5b_with_input("[9] [*9] [/2] [1->9] [oct] [bksp]")
        );
    }
}
