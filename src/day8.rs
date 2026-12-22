use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, digit1};
use nom::combinator::eof;

const FIXED_INPUT: &str = include_str!("input_8.txt");

pub fn day_8a() -> String {
    day_8a_with_input(FIXED_INPUT).to_string()
}

fn day_8a_with_input(input: &str) -> String {
    let parsed = parse(input);

    get_password_fast(parsed)
}

pub fn day_8b() -> String {
    day_8b_with_input(FIXED_INPUT).to_string()
}

fn day_8b_with_input(input: &str) -> String {
    let mut parsed = parse(input);
    // yes, really, that's 100 quadrillion
    // aka 10,000,000 squared (which, when you say it like that, doesn't sound so bad)
    parsed.password_start += 100_000_000_000_000;
    get_password_very_fast(&parsed)
}

fn get_num_possible_iters(buffer_length: usize) -> usize {
    buffer_length.div_ceil(2)
}

fn t(n: usize) -> usize {
    (n * (n + 1)) / 2
}

fn get_password_very_fast(parsed: &ParseResult) -> String {
    let seed = parsed.seed.as_bytes().to_vec();
    let mut output = vec![0; parsed.password_length];

    for i in 0..parsed.password_length {
        output[i] = get_character_direct(&seed, parsed.password_start + i - 1);
    }

    String::from_utf8(output).unwrap()
}

fn get_character_direct(seed: &[u8], idx: usize) -> u8 {
    let seed_length = seed.len();
    if idx < seed_length {
        return seed[idx];
    }

    // Ignoring the seed for iteration count
    // Iteration 0 has length 1 (SL .. SL+1)
    // Iteration 1 has length 2 (SL+1 .. SL + 3)
    // And so on. 0 is annoying so return early in that case
    if idx == seed_length {
        return seed[0];
    }

    let output_start = |iter: usize| seed_length + t(iter);

    // Doing an open-ended binary search to find the right iteration which contains the
    // desired index (we could probably do this with math, frankly, then adjust, but eh)

    let mut iter = 1; // already checked we're not in iteration 0

    let mut next_iter = iter * 2;

    while output_start(next_iter) <= idx {
        iter = next_iter;
        next_iter *= 2;
    }

    // COND: output_start <= idx < next_output_start
    // Keep going until next_iter = iter + 1

    while next_iter > iter + 1 {
        let mid_iter = (iter + next_iter) / 2;

        if output_start(mid_iter) > idx {
            next_iter = mid_iter;
        } else {
            iter = mid_iter;
        }
    }

    // Now, iter is the actual correct value, so we can just get the correct character out of the
    // previous iteration.

    // Because of the reversing, IS -> OE-1; IE-1 -> OS (that is, PASS[IS] = PASS[OE-1])
    // And more generally, IS + k -> OE-k-1, until k=iter_length and IE-1 -> OS
    // Thus OE-m comes from IS+m-1
    // So if idx = OE-m then m = OE-idx and PASS[idx] = PASS[OE-m] = PASS[IS+m-1]

    let iter_length = iter + 1;

    let input_start = iter;

    let output_start = seed_length + t(iter);
    let output_end = output_start + iter_length;

    let m = output_end - idx;
    get_character_direct(seed, input_start + m - 1)
}

fn get_accessible_length(seed_length: usize, buffer_length: usize) -> usize {
    let max_iters = get_num_possible_iters(buffer_length);
    seed_length + t(max_iters)
}

fn get_password_fast(parsed: ParseResult) -> String {
    // The basic idea is that in order to generate character N in the seed, we only need to look at
    // character sqrt(N) (ish) in the seed. Ish.

    let password_start = parsed.password_start - 1; // minus 1 due to 1-indexing in the input
    let password_end = password_start + parsed.password_length;

    let mut buffer: Vec<char> = parsed.seed.chars().collect();

    let seed_length = buffer.len();

    // The accessible length means how much stuff we could generate using only the seed we currently
    // have, without ever _accessing_ anything later.
    // Given a seed of length 5, we can do iterations 1 (0..1) and 2 (1..3), 3 (2..4), 4 (3..5), but not 5 (4..6)
    //      and so we can generate an output of size 5 + 1 + 2+ 3 + 4 = 15
    // Given a seed of length 30, we can do iterations 1 (0..1), 2 (1..3), 3 (2..3), ..., 15 (14..29), but not 16 (15 .. 31)
    //      and so we can generate an output of size 5+1+2+3+4+5+6+7+...+15 = 125

    let mut accessible_len = get_accessible_length(seed_length, buffer.len());

    let mut iter = 0;

    while accessible_len < password_end {
        let iter_start = iter;
        let iter_end = iter_start + iter + 1;
        let to_add: Vec<char> = buffer[iter_start..iter_end].to_vec();
        for c in to_add.into_iter().rev() {
            buffer.push(c);
        }

        accessible_len = get_accessible_length(seed_length, buffer.len());

        iter += 1;
    }

    // Now, we have enough seed to generate the password. This password is short, but it's at a
    // tremendous offset, so we iterate through the steps until a step would generate something
    // inside the pass password word, then actually create that. Then continue until we have enough
    // to generate the entire pass password word, then stop.

    assert!(
        password_start >= parsed.seed.len(),
        "This algorithm doesn't handle very small offsets"
    );

    let mut iter = 0;

    let mut output_buffer: Vec<char> = Vec::new();

    while output_buffer.len() < parsed.password_length {
        // first iteration is called zero, which starts at index 0 and has length 1
        let iter_length = iter + 1;

        let iter_input_start = iter;
        let iter_input_end = iter_input_start + iter_length;

        let iter_output_start = seed_length + t(iter);
        let iter_output_end = iter_output_start + iter_length;

        if iter_output_end >= password_start {
            let skip = if password_start > iter_output_start {
                password_start - iter_output_start
            } else {
                0
            };
            let take = parsed.password_length - output_buffer.len();

            for c in buffer[iter_input_start..iter_input_end]
                .iter()
                .copied()
                .rev()
                .skip(skip)
                .take(take)
            {
                output_buffer.push(c);
            }
        }

        iter += 1;
    }

    let pass_password_word: String = output_buffer.iter().copied().collect();

    pass_password_word
}

fn parse(input: &str) -> ParseResult<'_> {
    fn parse_seed(input: &str) -> IResult<&str, &str> {
        let (input, _) = tag("Seed: ")(input)?;
        let (input, seed) = alpha1(input)?;
        let (_, _) = eof(input)?;
        Ok(("", seed))
    }

    fn parse_start(input: &str) -> IResult<&str, usize> {
        let (input, _) = tag("Password start: ")(input)?;
        let (input, start) = digit1(input)?;
        let start: usize = start.parse().unwrap();
        let (_, _) = eof(input)?;
        Ok(("", start))
    }

    fn parse_length(input: &str) -> IResult<&str, usize> {
        let (input, _) = tag("Password length: ")(input)?;
        let (input, length) = digit1(input)?;
        let length: usize = length.parse().unwrap();
        let (_, _) = eof(input)?;
        Ok(("", length))
    }

    fn helper(input: &str) -> IResult<&str, ParseResult<'_>> {
        let mut lines = input.trim().lines();
        let seed = parse_seed(lines.next().unwrap())?.1;
        let start = parse_start(lines.next().unwrap())?.1;
        let length = parse_length(lines.next().unwrap())?.1;
        assert!(lines.next().is_none());

        Ok((
            "",
            ParseResult {
                seed,
                password_length: length,
                password_start: start,
            },
        ))
    }

    helper(input).unwrap().1
}

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
struct ParseResult<'a> {
    seed: &'a str,
    password_start: usize,
    password_length: usize,
}

#[cfg(test)]
mod tests {
    const TEST_INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn parse_test() {
        let actual = super::parse(TEST_INPUT);
        let expected = super::ParseResult {
            seed: "abcde",
            password_start: 60,
            password_length: 8,
        };
        assert_eq!(actual, expected);
    }

    #[test]
    fn sample_8a_test() {
        let actual = super::day_8a_with_input(TEST_INPUT);
        assert_eq!("dceacbed", actual);
    }

    #[test]
    fn sample_8b_test() {
        let actual = super::day_8b_with_input(TEST_INPUT);
        assert_eq!("edebcaac", actual);
    }

    #[test]
    fn get_character_direct_test() {
        let seed = "abcde".as_bytes().to_vec();
        let outputs = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
            .as_bytes()
            .to_vec();

        for i in 0..outputs.len() {
            assert_eq!(super::get_character_direct(&seed, i), outputs[i]);
        }
    }

    #[test]
    fn accessible_len_tests() {
        assert_eq!(super::get_num_possible_iters(1), 1);
        assert_eq!(super::get_num_possible_iters(2), 1);
        assert_eq!(super::get_num_possible_iters(3), 2);
        assert_eq!(super::get_num_possible_iters(5), 3);
        assert_eq!(super::get_num_possible_iters(8), 4);
        assert_eq!(super::get_num_possible_iters(11), 6);

        assert_eq!(super::t(1), 1);
        assert_eq!(super::t(2), 3);
        assert_eq!(super::t(3), 6);
        assert_eq!(super::t(5), 1 + 2 + 3 + 4 + 5);

        assert_eq!(super::get_accessible_length(5, 5), 5 + 1 + 2 + 3);
    }
}
