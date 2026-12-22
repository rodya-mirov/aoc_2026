use std::fmt::{Debug, Formatter};

const FIXED_INPUT: &str = include_str!("input_9.txt");

pub fn day_9a() -> String {
    day_9a_with_input(FIXED_INPUT).to_string()
}

fn day_9a_with_input(input: &str) -> u64 {
    let mut board = parse(input);
    fill_board(&mut board);
    price_board(&board)
}

pub fn day_9b() -> String {
    day_9b_with_input(FIXED_INPUT).to_string()
}

fn day_9b_with_input(input: &str) -> u64 {
    unimplemented!()
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Tile {
    Obstruction,
    Pathway(Pathway),
}

impl Debug for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Obstruction => write!(f, "#"),
            Self::Pathway(p) => write!(f, "{p:?}"),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Direction {
    U,
    D,
    L,
    R,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Pathway {
    Unknown, // .
    // indicates the two directions it connects to
    DR, // F
    DL, // 7
    UR, // L
    UL, // J
    UD, // |
    LR, // -
}

impl From<Pathway> for Tile {
    fn from(value: Pathway) -> Self {
        Self::Pathway(value)
    }
}

impl Debug for Pathway {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let out_char = match self {
            Self::Unknown => '.',
            Self::DR => 'F',
            Self::DL => '7',
            Self::UR => 'L',
            Self::UL => 'J',
            Self::UD => '|',
            Self::LR => '-',
        };
        write!(f, "{out_char}")
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
struct Board {
    rows: Vec<Vec<Tile>>,
}

impl Board {
    // Returns true if it is a pathway, false if it's not a pathway, and None if we don't know
    // connecting_dir is the direction it's going TO (so "up" means does this square connect to
    // the square above it)
    fn is_open(&self, x: isize, y: isize, connecting_dir: Direction) -> Option<bool> {
        if y < 0 || y >= self.rows.len() as isize {
            Some(false)
        } else if x < 0 || x >= self.rows[0].len() as isize {
            Some(false)
        } else {
            match self.rows[y as usize][x as usize] {
                Tile::Obstruction => Some(false),
                Tile::Pathway(p) => match p {
                    Pathway::Unknown => None,
                    Pathway::UL => {
                        Some(connecting_dir == Direction::U || connecting_dir == Direction::L)
                    }
                    Pathway::DR => {
                        Some(connecting_dir == Direction::D || connecting_dir == Direction::R)
                    }
                    Pathway::DL => {
                        Some(connecting_dir == Direction::D || connecting_dir == Direction::L)
                    }
                    Pathway::UR => {
                        Some(connecting_dir == Direction::U || connecting_dir == Direction::R)
                    }
                    Pathway::UD => {
                        Some(connecting_dir == Direction::U || connecting_dir == Direction::D)
                    }
                    Pathway::LR => {
                        Some(connecting_dir == Direction::L || connecting_dir == Direction::R)
                    }
                },
            }
        }
    }

    // Returns the desired state if this is solvable. Also returns the current state if it's solved.
    fn try_solve(&self, x: usize, y: usize) -> Option<Tile> {
        if self.rows[y][x] != Tile::Pathway(Pathway::Unknown) {
            return Some(self.rows[y][x]);
        }

        let up_conn = self.is_open(x as isize, y as isize - 1, Direction::D);
        let down_conn = self.is_open(x as isize, y as isize + 1, Direction::U);
        let left_conn = self.is_open(x as isize - 1, y as isize, Direction::R);
        let right_conn = self.is_open(x as isize + 1, y as isize, Direction::L);

        let confirmed_connection_count = [up_conn, down_conn, left_conn, right_conn]
            .iter()
            .copied()
            .filter(|b| b == &Some(true))
            .count();
        let confirmed_non_connection_count = [up_conn, down_conn, left_conn, right_conn]
            .iter()
            .copied()
            .filter(|b| b == &Some(false))
            .count();

        if confirmed_connection_count > 2 || confirmed_non_connection_count > 2 {
            panic!(
                "Should never have more than two required connections! No plusses or T-connections!"
            );
        } else if confirmed_connection_count == 2 {
            Some(Tile::Pathway(
                match (up_conn, down_conn, left_conn, right_conn) {
                    (Some(true), Some(true), _, _) => Pathway::UD,
                    (Some(true), _, Some(true), _) => Pathway::UL,
                    (Some(true), _, _, Some(true)) => Pathway::UR,
                    (_, Some(true), Some(true), _) => Pathway::DL,
                    (_, Some(true), _, Some(true)) => Pathway::DR,
                    (_, _, Some(true), Some(true)) => Pathway::LR,
                    _other => panic!(
                        "That should actually be exhaustive, since there are only two confirmed connections"
                    ),
                },
            ))
        } else if confirmed_non_connection_count == 2 {
            Some(Tile::Pathway(
                match (up_conn, down_conn, left_conn, right_conn) {
                    (Some(false), Some(false), _, _) => Pathway::LR,
                    (Some(false), _, Some(false), _) => Pathway::DR,
                    (Some(false), _, _, Some(false)) => Pathway::DL,
                    (_, Some(false), Some(false), _) => Pathway::UR,
                    (_, Some(false), _, Some(false)) => Pathway::UL,
                    (_, _, Some(false), Some(false)) => Pathway::UD,
                    _other => panic!(
                        "That should actually be exhaustive, since there are only two confirmed non-connections"
                    ),
                },
            ))
        } else {
            None
        }
    }
}

fn price_board(board: &Board) -> u64 {
    board
        .rows
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            row.iter()
                .copied()
                .enumerate()
                .map(|(col_idx, tile)| {
                    let base_cost: u64 = match tile {
                        Tile::Obstruction => 0,
                        Tile::Pathway(p) => match p {
                            Pathway::Unknown => 0,
                            Pathway::UD => 2,
                            Pathway::LR => 3,
                            Pathway::DR => 5,
                            Pathway::DL => 7,
                            Pathway::UR => 11,
                            Pathway::UL => 13,
                        },
                    };
                    base_cost * (1 + (row_idx as u64) + (1000 * (col_idx as u64)))
                })
                .sum::<u64>()
        })
        .sum()
}

fn parse(input: &str) -> Board {
    let rows = input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| match c {
                    '#' => Tile::Obstruction,
                    '.' => Tile::Pathway(Pathway::Unknown),
                    '-' => Tile::Pathway(Pathway::LR),
                    '|' => Tile::Pathway(Pathway::UD),
                    'F' => Tile::Pathway(Pathway::DR),
                    '7' => Tile::Pathway(Pathway::DL),
                    'L' => Tile::Pathway(Pathway::UR),
                    'J' => Tile::Pathway(Pathway::UL),
                    other => panic!("Unknown character {other}"),
                })
                .collect()
        })
        .collect();

    Board { rows }
}

fn fill_board(board: &mut Board) {
    if board.rows.is_empty() || board.rows[0].is_empty() {
        return;
    }

    let height = board.rows.len();
    let width = board.rows[0].len();

    // TODO perf: there are smarter ways to schedule this work
    loop {
        let mut made_change = false;

        for y in 0..height {
            for x in 0..width {
                if board.rows[y][x] != Tile::Pathway(Pathway::Unknown) {
                    continue;
                }

                if let Some(tile) = board.try_solve(x, y) {
                    board.rows[y][x] = tile;
                    made_change = true;
                }
            }
        }

        if !made_change {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_test() {
        let input = "F-7.
|#|.
L-.J";

        let expected = Board {
            rows: vec![
                vec![
                    Pathway::DR.into(),
                    Pathway::LR.into(),
                    Pathway::DL.into(),
                    Pathway::Unknown.into(),
                ],
                vec![
                    Pathway::UD.into(),
                    Tile::Obstruction,
                    Pathway::UD.into(),
                    Pathway::Unknown.into(),
                ],
                vec![
                    Pathway::UR.into(),
                    Pathway::LR.into(),
                    Pathway::Unknown.into(),
                    Pathway::UL.into(),
                ],
            ],
        };

        assert_eq!(parse(input), expected);
    }

    #[test]
    fn price_test() {
        let input = "F-7
|#|
L-J";

        assert_eq!(price_board(&parse(input)), 50104);

        let input = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        assert_eq!(price_board(&parse(input)), 1853455);
    }

    #[test]
    fn board_ops_test() {
        let board = parse(
            "
F-.
|#|
L-J",
        );

        for y in 0..3 {
            for x in 0..3 {
                if x == 2 && y == 0 {
                    assert_eq!(board.try_solve(x, y), Some(Tile::Pathway(Pathway::DL)));
                } else {
                    assert_eq!(board.try_solve(x, y), Some(board.rows[y][x]));
                }
            }
        }
    }

    fn fill_test(input: &str, expected: &str) {
        let mut board = parse(input);
        fill_board(&mut board);

        assert_eq!(board, parse(expected));
    }

    #[test]
    fn fill_test_vacuous() {
        let input = "
F-7
|#|
L-J";

        // already filled
        fill_test(input, input);
    }

    #[test]
    fn fill_test_one_place() {
        let input = "
F-.
|#|
L-J";

        let expected = "
F-7
|#|
L-J";

        fill_test(input, expected);
    }

    #[test]
    fn fill_test_three_places() {
        let input = "
F..
|#.
L-J";

        // 7 comes in after one round,
        // then - and | based on that
        let expected = "
F-7
|#|
L-J";

        fill_test(input, expected);
    }

    #[test]
    fn fill_test_larger() {
        let input = "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let expected = "
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        fill_test(input, expected);
    }

    #[test]
    fn sample_9a_test() {
        let input = "F-7
|#|
L-J";

        assert_eq!(day_9a_with_input(input), 50104);

        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        assert_eq!(day_9a_with_input(input), 1853455);
    }

    #[test]
    fn sample_9b_test() {
        unimplemented!()
    }
}
