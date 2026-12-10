use std::collections::HashSet;

const FIXED_INPUT: &str = include_str!("input_4.txt");

pub fn day_4a() -> String {
    day_4a_with_input(FIXED_INPUT).to_string()
}

fn day_4a_with_input(input: &str) -> usize {
    input.lines().map(day_4a_with_input_line).sum()
}

fn day_4a_with_input_line(line: &str) -> usize {
    // Gonna do this sloppily: just try every possible solution of length 1, then 2, then etc.
    // If it turns out to be performant we'll ship it
    let colors: Vec<MaybeColor> = line
        .trim()
        .chars()
        .map(|c| MaybeColor::try_from(c).unwrap())
        .collect();

    let seen: HashSet<Color> = colors
        .iter()
        .copied()
        .filter_map(|c| match c {
            MaybeColor::Known(c) => Some(c),
            MaybeColor::Unknown => None,
        })
        .collect();

    // If it's all question marks, or a single color, then it's easy, just repeat any color
    // or the one color we see, fine
    if seen.is_empty() || seen.len() == 1 {
        return 1;
    }

    // OK so the key observation here is that, for a given pattern length, the correctness of each
    // instruction can be verified independently of the others. And it either doesn't matter
    // (if everything is ?) or it's uniquely solvable (only one non-?) or it's unsolvable (multiple
    // non-? colors). So we can, for each pattern length, check if it's possible to solve for that
    // pattern lenght.

    for pattern_length in 1.. {
        let mut broken = false;
        for offset in 0 .. pattern_length {
            if !solvable(offset, pattern_length, &colors) {
                broken = true;
                break;
            }
        }
        if !broken {
            return pattern_length;
        }
    }

    unreachable!()
}

fn solvable(offset: usize, pattern_length: usize, colors: &[MaybeColor]) -> bool {
    let mut idx = offset;

    let mut seen = MaybeColor::Unknown;

    while idx < colors.len() {
        seen = match (seen, colors[idx]) {
            (MaybeColor::Unknown, next) => next,
            (starting, MaybeColor::Unknown) => starting,
            (MaybeColor::Known(s), MaybeColor::Known(n)) => {
                if s == n {
                    seen
                } else {
                    return false;
                }
            }
        };
        idx += pattern_length;
    }

    true
}

pub fn day_4b() -> String {
    day_4b_with_input(FIXED_INPUT).to_string()
}

fn day_4b_with_input(input: &str) -> usize {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    day_4a_with_input_line(&cleaned)
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum MaybeColor {
    Unknown,
    Known(Color),
}

impl TryFrom<char> for MaybeColor {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(MaybeColor::Unknown),
            other => Color::try_from(other).map(MaybeColor::Known),
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl TryFrom<char> for Color {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            other => return Err(other),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::day4::{day_4a_with_input, day_4a_with_input_line, day_4b_with_input};

    #[test]
    fn sample_4a_test() {
        assert_eq!(3, day_4a_with_input_line("rgbrgbrgbr"));
        assert_eq!(2, day_4a_with_input_line("?rv"));
        assert_eq!(5, day_4a_with_input_line("o??v???y"));
        assert_eq!(4, day_4a_with_input_line("??bg?v??"));
        assert_eq!(1, day_4a_with_input_line("??b?????"));
        assert_eq!(1, day_4a_with_input_line("???"));
    }
    #[test]
    fn sample_4a_bulk_test() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(16, day_4a_with_input(input))
    }

    #[test]
    fn sample_4b_test() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(16, day_4b_with_input(input));
    }
}
