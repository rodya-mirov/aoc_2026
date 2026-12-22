use std::collections::HashSet;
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
    let mut board = parse(input);

    recursive_solve_board(&mut board);

    price_board(&board)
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

#[derive(Clone, Eq, PartialEq)]
struct Board {
    rows: Vec<Vec<Tile>>,
}

struct SolnBitmap {
    map: usize,
}

const UL_MASK: usize = 1 << 0;
const UR_MASK: usize = 1 << 1;
const DL_MASK: usize = 1 << 2;
const DR_MASK: usize = 1 << 3;
const UD_MASK: usize = 1 << 4;
const LR_MASK: usize = 1 << 5;

impl SolnBitmap {
    fn open() -> Self {
        SolnBitmap {
            map: UL_MASK | UR_MASK | DL_MASK | DR_MASK | UD_MASK | LR_MASK,
        }
    }

    fn closed() -> Self {
        SolnBitmap { map: 0 }
    }

    fn get_flag(&self, mask: usize) -> bool {
        (self.map & mask) > 0
    }

    fn set_flag(&mut self, mask: usize, val: bool) {
        if val {
            self.map |= mask;
        } else {
            self.map &= !mask;
        }
    }

    fn possibilities(&self) -> impl Iterator<Item = Pathway> {
        [
            (Pathway::UL, UL_MASK),
            (Pathway::UR, UR_MASK),
            (Pathway::UD, UD_MASK),
            (Pathway::LR, LR_MASK),
            (Pathway::DL, DL_MASK),
            (Pathway::DR, DR_MASK),
        ]
        .iter()
        .copied()
        .filter_map(|(pathway, mask)| {
            if self.get_flag(mask) {
                Some(pathway)
            } else {
                None
            }
        })
    }
}

impl Board {
    // Returns true if it is a pathway, false if it's not a pathway, and None if we don't know
    // connecting_dir is the direction it's going TO (so "up" means does this square connect to
    // the square above it)
    fn is_open(&self, x: isize, y: isize, connecting_dir: Direction) -> Option<bool> {
        if y < 0 || y >= self.rows.len() as isize || x < 0 || x >= self.rows[0].len() as isize {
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

    /// Return the set of all possibilities it could be. if the tile is already filled, return [].
    /// If the tile is unsolvable, return [].
    fn possibilities(&self, x: usize, y: usize) -> SolnBitmap {
        match self.rows[y][x] {
            Tile::Obstruction => SolnBitmap::closed(),
            Tile::Pathway(Pathway::DL) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(DL_MASK, true);
                out
            }
            Tile::Pathway(Pathway::DR) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(DR_MASK, true);
                out
            }
            Tile::Pathway(Pathway::UR) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(UR_MASK, true);
                out
            }
            Tile::Pathway(Pathway::UL) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(UL_MASK, true);
                out
            }
            Tile::Pathway(Pathway::UD) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(UD_MASK, true);
                out
            }
            Tile::Pathway(Pathway::LR) => {
                let mut out = SolnBitmap::closed();
                out.set_flag(LR_MASK, true);
                out
            }
            Tile::Pathway(Pathway::Unknown) => {
                let mut out = SolnBitmap::open();
                // can connect to UP. Some(true): must connect. Some(false): must not connect.
                match self.is_open(x as isize, y as isize - 1, Direction::D) {
                    None => {}
                    // block anything not containing U
                    Some(true) => {
                        out.set_flag(DL_MASK, false);
                        out.set_flag(DR_MASK, false);
                        out.set_flag(LR_MASK, false);
                    }
                    // block anything containing U
                    Some(false) => {
                        out.set_flag(UL_MASK, false);
                        out.set_flag(UR_MASK, false);
                        out.set_flag(UD_MASK, false);
                    }
                }
                // can connect to DOWN. Some(true): must connect. Some(false): must not connect.
                match self.is_open(x as isize, y as isize + 1, Direction::U) {
                    None => {}
                    // block anything not containing D
                    Some(true) => {
                        out.set_flag(UR_MASK, false);
                        out.set_flag(UL_MASK, false);
                        out.set_flag(LR_MASK, false);
                    }
                    // block anything containing D
                    Some(false) => {
                        out.set_flag(DL_MASK, false);
                        out.set_flag(DR_MASK, false);
                        out.set_flag(UD_MASK, false);
                    }
                }
                // can connect to LEFT. Some(true): must connect. Some(false): must not connect.
                match self.is_open(x as isize - 1, y as isize, Direction::R) {
                    None => {}
                    // block anything not containing L
                    Some(true) => {
                        out.set_flag(UR_MASK, false);
                        out.set_flag(UD_MASK, false);
                        out.set_flag(DR_MASK, false);
                    }
                    // block anything containing L
                    Some(false) => {
                        out.set_flag(UL_MASK, false);
                        out.set_flag(DL_MASK, false);
                        out.set_flag(LR_MASK, false);
                    }
                }
                // can connect to RIGHT. Some(true): must connect. Some(false): must not connect.
                match self.is_open(x as isize + 1, y as isize, Direction::L) {
                    None => {}
                    // block anything not containing R
                    Some(true) => {
                        out.set_flag(UL_MASK, false);
                        out.set_flag(DL_MASK, false);
                        out.set_flag(UD_MASK, false);
                    }
                    // block anything containing R
                    Some(false) => {
                        out.set_flag(UR_MASK, false);
                        out.set_flag(DR_MASK, false);
                        out.set_flag(LR_MASK, false);
                    }
                }
                out
            }
        }
    }

    // Returns the desired state if this is solvable. Also returns the current state if it's solved.
    fn try_solve(&self, x: usize, y: usize) -> TileSolveResult {
        if self.rows[y][x] != Tile::Pathway(Pathway::Unknown) {
            return TileSolveResult::Solved(self.rows[y][x]);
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
            TileSolveResult::Unsolvable
        } else if confirmed_connection_count == 2 {
            TileSolveResult::Solved(Tile::Pathway(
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
            TileSolveResult::Solved(Tile::Pathway(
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
            TileSolveResult::Unknown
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

impl Debug for Board {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.rows.is_empty() {
            return write!(f, "[]");
        }

        for row in &self.rows {
            writeln!(f)?;
            for t in row.iter() {
                write!(f, "{t:?}")?;
            }
        }

        Ok(())
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum RecursiveSolveResult {
    Solved,
    Unsolvable,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum SolveResult {
    Solved,
    Incomplete,
    Unsolvable,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum TileSolveResult {
    Solved(Tile),
    Unknown,
    Unsolvable,
}

fn recursive_solve_board(board: &mut Board) -> RecursiveSolveResult {
    match fill_board(board) {
        SolveResult::Solved => {
            if check_can_be_valid_circuit(board) {
                RecursiveSolveResult::Solved
            } else {
                // We got a full board, but it's not a valid circuit, so it's impossible
                RecursiveSolveResult::Unsolvable
            }
        }
        SolveResult::Unsolvable => RecursiveSolveResult::Unsolvable,
        SolveResult::Incomplete => {
            if !check_can_be_valid_circuit(board) {
                return RecursiveSolveResult::Unsolvable;
            }

            let Some((x, y)) = find_empty_square(board) else {
                panic!("If it's incomplete there should be an empty square somewhere")
            };

            for possibility in board.possibilities(x, y).possibilities() {
                let mut inner_board = board.clone();
                inner_board.rows[y][x] = Tile::Pathway(possibility);
                match recursive_solve_board(&mut inner_board) {
                    RecursiveSolveResult::Solved => {
                        *board = inner_board;
                        return RecursiveSolveResult::Solved;
                    }
                    RecursiveSolveResult::Unsolvable => {
                        // fine
                    }
                }
            }

            // every possibility was bad, so the board can't be solved
            RecursiveSolveResult::Unsolvable
        }
    }
}

fn check_can_be_valid_circuit(board: &Board) -> bool {
    // Needs to be applied proactively, before the board is complete. So what we'll do is check that
    // if any loop is complete, but doesn't contain the entire board, then it's a fail. Equivalently,
    // a flood fill, where every `.` is connected to every point it's not explicitly banned from

    let (x, y) = 'sweep: {
        for y in 0..board.rows.len() {
            for x in 0..board.rows[0].len() {
                if board.rows[y][x] != Tile::Obstruction {
                    break 'sweep (x, y);
                }
            }
        }

        return true; // all obstructions, whatever
    };

    // positions (x, y) which we have already looked at
    let mut seen_positions: HashSet<(usize, usize)> = HashSet::new();
    let mut component = HashSet::new();
    let mut to_process = vec![(x, y)];

    while let Some((x, y)) = to_process.pop() {
        if !seen_positions.insert((x, y)) {
            continue;
        }

        component.insert((x, y));

        match board.rows[y][x] {
            Tile::Obstruction => {
                panic!("Should not connect to an obstruction! Code bug upstream!")
            }
            Tile::Pathway(p) => match p {
                Pathway::Unknown => {
                    if board.is_open(x as isize - 1, y as isize, Direction::R) != Some(false) {
                        to_process.push((x - 1, y));
                    }
                    if board.is_open(x as isize + 1, y as isize, Direction::L) != Some(false) {
                        to_process.push((x + 1, y));
                    }
                    if board.is_open(x as isize, y as isize - 1, Direction::D) != Some(false) {
                        to_process.push((x, y - 1));
                    }
                    if board.is_open(x as isize, y as isize + 1, Direction::U) != Some(false) {
                        to_process.push((x, y + 1));
                    }
                }
                Pathway::DR => {
                    to_process.push((x, y + 1));
                    to_process.push((x + 1, y));
                }
                Pathway::DL => {
                    to_process.push((x, y + 1));
                    to_process.push((x - 1, y));
                }
                Pathway::UR => {
                    to_process.push((x, y - 1));
                    to_process.push((x + 1, y));
                }
                Pathway::UL => {
                    to_process.push((x, y - 1));
                    to_process.push((x - 1, y));
                }
                Pathway::UD => {
                    to_process.push((x, y - 1));
                    to_process.push((x, y + 1));
                }
                Pathway::LR => {
                    to_process.push((x - 1, y));
                    to_process.push((x + 1, y));
                }
            },
        }
    }

    let component_size = component.len();
    let required_size = board
        .rows
        .iter()
        .flatten()
        .filter(|tile| matches!(tile, Tile::Pathway(_)))
        .count();

    required_size == component_size
}

fn find_empty_square(board: &Board) -> Option<(usize, usize)> {
    if board.rows.is_empty() {
        return None;
    }

    let height = board.rows.len();
    let width = board.rows[0].len();

    for y in 0..height {
        for x in 0..width {
            if board.rows[y][x] == Tile::Pathway(Pathway::Unknown) {
                return Some((x, y));
            }
        }
    }

    None
}

fn fill_board(board: &mut Board) -> SolveResult {
    if board.rows.is_empty() || board.rows[0].is_empty() {
        return SolveResult::Solved;
    }

    let height = board.rows.len();
    let width = board.rows[0].len();

    // TODO perf: there are smarter ways to schedule this work
    loop {
        let mut made_change = false;
        let mut all_complete = true;

        for y in 0..height {
            for x in 0..width {
                if board.rows[y][x] != Tile::Pathway(Pathway::Unknown) {
                    continue;
                }

                match board.try_solve(x, y) {
                    TileSolveResult::Unsolvable => {
                        return SolveResult::Unsolvable;
                    }
                    TileSolveResult::Solved(tile) => {
                        board.rows[y][x] = tile;
                        made_change = true;
                    }
                    TileSolveResult::Unknown => {
                        all_complete = false;
                    }
                }
            }
        }

        if all_complete {
            return SolveResult::Solved;
        }

        if !made_change {
            return SolveResult::Incomplete;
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
                    assert_eq!(
                        board.try_solve(x, y),
                        TileSolveResult::Solved(Tile::Pathway(Pathway::DL))
                    );
                } else {
                    assert_eq!(
                        board.try_solve(x, y),
                        TileSolveResult::Solved(board.rows[y][x])
                    );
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

    fn recursive_solve_test(input: &str, expected: &str) {
        let mut board = parse(input);
        recursive_solve_board(&mut board);

        assert_eq!(
            board,
            parse(expected),
            "Expected and actual did not match; original board: {:?}",
            parse(input)
        );
    }

    #[test]
    fn recursive_fill_test_simple() {
        let input = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        let expected = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

        recursive_solve_test(input, expected);
    }

    #[test]
    fn recursive_fill_test_bigger() {
        let input = "\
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

        let expected = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

        recursive_solve_test(input, expected);
    }

    #[test]
    fn sample_9b_test() {
        let input = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        assert_eq!(day_9b_with_input(input), 662985);
    }

    #[test]
    fn sample_9b_test_larger() {
        let input = "\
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

        assert_eq!(day_9b_with_input(input), 2663193);
    }
}
