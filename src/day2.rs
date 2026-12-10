const FIXED_INPUT: &str = include_str!("input_2.txt");

pub fn day_2a() -> String {
    day_2a_with_input(FIXED_INPUT).to_string()
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Hash, Copy, Clone)]
struct Place(u8);

impl Place {
    fn prev(self) -> Self {
        if self.0 == 0 {
            Place(5)
        } else {
            Place(self.0 - 1)
        }
    }
}

fn char_to_place(c: char) -> Place {
    Place(match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("Unknown beacon color {other}")
    })
}

fn travel_distance(current_pos: Place, next_pos: Place) -> u64 {
    if next_pos == current_pos {
        6
    } else if next_pos > current_pos {
        next_pos.0 as u64 - current_pos.0 as u64
    } else {
        next_pos.0 as u64 + 6 - current_pos.0 as u64
    }
}

fn day_2a_with_input(input: &str) -> u64 {
    // r=0, o=1, y=2, g=3, b=4, v=5, etc.
    let mut current_pos = Place(0);

    let mut dist = 0;

    let mut proceed = |next_pos: Place| {
        dist += travel_distance(current_pos, next_pos);
        current_pos = next_pos;
    };

    for c in input.trim().chars() {
        proceed(char_to_place(c))
    }

    dist
}

pub fn day_2b() -> String {
    day_2b_with_input(FIXED_INPUT).to_string()
}

fn day_2b_with_input(input: &str) -> u64 {
    let mut counts_with_mult: [usize; 6] = [0; 6];
    for c in input.trim().chars() {
        let p = char_to_place(c);
        counts_with_mult[p.0 as usize] += 1;
    }

    let mut current_pos = Place(0);

    let mut dist = 0;

    loop {
        if counts_with_mult[current_pos.0 as usize] > 0 {
            dist += 6 * (counts_with_mult[current_pos.0 as usize] as u64);
            counts_with_mult[current_pos.0 as usize] = 0;
            continue;
        }

        let mut next_pos = current_pos;
        let mut changed = false;
        for _ in 0 .. 6 {
            next_pos = next_pos.prev();
            if counts_with_mult[next_pos.0 as usize] > 0 {
                dist += travel_distance(current_pos, next_pos);
                current_pos = next_pos;
                counts_with_mult[next_pos.0 as usize] -= 1;
                changed = true;
                break;
            }
        }

        if !changed {
            break;
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_2a_test() {
        assert_eq!(super::day_2a_with_input("roygbv"), 11);
        assert_eq!(super::day_2a_with_input("vbgyor"), 30);
        assert_eq!(super::day_2a_with_input("vvvvvv"), 35);
    }

    #[test]
    fn sample_2b_test() {
        assert_eq!(super::day_2b_with_input("rybryb"), 32);
        assert_eq!(super::day_2b_with_input("vrvbvg"), 33);
        assert_eq!(super::day_2b_with_input("groovyyoyo"), 55);
        assert_eq!(super::day_2b_with_input("roygbvroygbvroygbv"), 103);
    }
}