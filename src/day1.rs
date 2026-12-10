use std::collections::HashMap;

const FIXED_INPUT: &str = include_str!("input_1.txt");

pub fn day_1a() -> String {
    day_1a_with_input(FIXED_INPUT).to_string()
}

fn day_1a_with_input(input: &str) -> u64 {
    let mut counts_with_multiplicity = HashMap::new();

    for line in input.lines() {
        let num: u64 = line.parse().unwrap();
        *counts_with_multiplicity.entry(num).or_default() += 1;
    }

    let mut counts_list: Vec<(u64, usize)> = Vec::new();

    for (val, count) in counts_with_multiplicity {
        counts_list.push((val, count));
    }

    // sort descending by multiplicity
    counts_list.sort_by(|(_, a_mult), (_, b_mult)| b_mult.cmp(a_mult));

    counts_list
        .iter()
        .map(|(num, _mult)| *num)
        .take(3)
        .product()
}

pub fn day_1b() -> String {
    day_1b_with_input(FIXED_INPUT).to_string()
}

fn day_1b_with_input(input: &str) -> u64 {
    let mut counts_with_multiplicity = HashMap::new();

    for line in input.lines() {
        let num: u64 = line.parse().unwrap();
        *counts_with_multiplicity.entry(num).or_default() += 1;
    }

    let mut counts_list: Vec<(u64, usize)> = Vec::new();

    for (val, count) in counts_with_multiplicity {
        counts_list.push((val, count));
    }

    // sort ascending by multiplicity
    counts_list.sort_by(|(_, a_mult), (_, b_mult)| b_mult.cmp(a_mult).reverse());

    counts_list
        .iter()
        .map(|(num, _mult)| *num)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn sample_1a_test() {
        let expected = 76 * 57 * 43;
        let actual = super::day_1a_with_input(TEST_INPUT);
        assert_eq!(expected, actual);
    }

    #[test]
    fn sample_1b_test() {
        let expected = 45 * 78 * 55;
        let actual = super::day_1b_with_input(TEST_INPUT);
        assert_eq!(expected, actual);
    }
}
