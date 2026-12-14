use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, digit1};
use nom::combinator::{eof, opt};
use nom::{IResult, Parser};
use std::collections::HashMap;
use std::ops::{Add, Sub};
use std::sync::{Arc, Mutex};

const FIXED_INPUT: &str = include_str!("input_7.txt");

pub fn day_7a() -> String {
    day_7a_with_input(FIXED_INPUT).to_string()
}

const TARGET_VALUE_A: &str = "SHOVEL";
const TARGET_VALUE_B: &str = "X";

fn day_7a_with_input(input: &str) -> String {
    solve_for_target(input, TARGET_VALUE_A)
}

pub fn day_7b() -> String {
    day_7b_with_input(FIXED_INPUT).to_string()
}

fn day_7b_with_input(input: &str) -> String {
    solve_for_target(input, TARGET_VALUE_B)
}

fn solve_for_target(input: &str, target: &str) -> String {
    let node_namer = NodeNamer::new();
    let clues = parse(input, &node_namer);

    let target = node_namer.get_id(target);

    // TODO: use the ids and turn this into a matrix with a row for each clue and a column for
    //       each variable, plus two for the targets, then row reduce, then find the answer
    //       through search
    let num_clues = clues.len();
    let num_vars = node_namer.num_vars();
    let num_cols = num_vars + 2;
    let x_coord_col = num_vars;
    let y_coord_col = num_vars + 1;

    let mut matrix = vec![vec![0_f64; num_cols]; num_clues]; // index is [y][x], which is, [clue index][var number]

    for (clue_idx, clue) in clues.into_iter().enumerate() {
        let row = &mut matrix[clue_idx];

        match clue.1 {
            Clue::At { coord } => {
                row[clue.0.0] = 1.0;
                row[x_coord_col] = coord.x as f64;
                row[y_coord_col] = coord.y as f64;
            }
            Clue::From { source, difference } => {
                // clue.0 = source + difference
                // clue.0 - source = difference
                row[clue.0.0] = 1.0;
                row[source.0] = -1.0;
                row[x_coord_col] = difference.x as f64;
                row[y_coord_col] = difference.y as f64;
            }
            Clue::Between { a, b } => {
                // clue.0 = (a + b)/2
                // clue.0 - 0.5 a - 0.5 b = 0
                row[clue.0.0] = 1.0;
                row[a.0] = -0.5;
                row[b.0] = -0.5;
            }
        }
    }

    // Row-reduce the matrix ...
    row_reduce(&mut matrix);

    // Then find the row where row[target.0] == 1, then get the x and y
    for row in matrix.iter() {
        if row[target.0] > 0.0 {
            for c in 0..num_vars {
                if c != target.0 && row[c] != 0.0 {
                    panic!(
                        "Could not fully specify node; pivot row for target did not clear out other variables"
                    );
                }
            }
            let x = row[x_coord_col] / row[target.0];
            let y = row[y_coord_col] / row[target.0];

            return format!("{x:.0},{y:.0}");
        }
    }

    panic!("Clue problems -- reduced the target node right out of the matrix!");
}

fn row_reduce(matrix: &mut [Vec<f64>]) {
    if matrix.is_empty() || matrix[0].is_empty() {
        return;
    }

    let num_rows = matrix.len();
    let num_cols = matrix[0].len();

    let mut pivot_col = 0;
    let mut pivoted_rows = 0;

    // By design the incoming matrix is probably not a square, so we can end if we run out of
    // columns or if we run out of rows
    while pivot_col < num_cols && pivoted_rows < num_rows {
        // CONDITION: For any col < pivot_col, there is exactly one row where row[col] != 0,
        //            and in that row, row[col] = 1, and for all c < col, row[c] = 0,
        //            and for all other rows row2, row2[col] = 0
        //            OR (and this happens if things are underspecified) every row has row[col] = 0
        // CONDITION: the "pivot rows" (any row which is a pivot for a column) are arranged in
        //            ascending order (if a < b, then pivot_row_idx(a) < pivot_row_idx(b))
        //            and a row is a pivot row iff its index is <pivoted_row

        // First, scan through and find the first row where the column is nonzero
        let mut pivot_row = None;
        for row_idx in pivoted_rows..num_rows {
            if matrix[row_idx][pivot_col] != 0.0 {
                pivot_row = Some(row_idx);
                break;
            }
        }

        match pivot_row {
            None => {
                // Can't solve that column, hope it wasn't important
                pivot_col += 1;
                continue;
            }
            Some(pivot_row) => {
                matrix.swap(pivot_row, pivoted_rows);
            }
        };

        // Now the pivot row is at pivoted_rows; we just need to uniformize the row and clear out
        // everything else

        // PERF NOTE: in the operations here we can start our ops at pivot_col, since
        // in the pivot row, everything with c < pivot_col has matrix[pivot_row][c] == 0
        // This cuts runtime by about 25%

        // matrix[pivot_row] /= matrix[pivot_row][pivot_col]
        {
            let divisor = matrix[pivoted_rows][pivot_col];
            for c in pivot_col..num_cols {
                matrix[pivoted_rows][c] /= divisor;
            }
        }

        for r in 0..num_rows {
            if r == pivoted_rows {
                continue;
            }

            // matrix[r] -= matrix[r][pivot_col] * matrix[pivot_row]
            {
                let mult = matrix[r][pivot_col];
                for c in pivot_col..num_cols {
                    matrix[r][c] -= mult * matrix[pivoted_rows][c];
                }
            }
        }

        // Final cleanup and setup for the next phase
        pivoted_rows += 1;
        pivot_col += 1;
    }
}

#[derive(Eq, PartialEq, Debug)]
enum Clue {
    At {
        coord: Coordinate,
    },
    From {
        source: NodeName,
        difference: Coordinate,
    },
    Between {
        a: NodeName,
        b: NodeName,
    },
}

fn parse(input: &str, node_namer: &NodeNamer) -> Vec<CluePair> {
    input
        .trim()
        .lines()
        .map(|line| parse_line(line, node_namer))
        .collect()
}

fn parse_line(line: &str, node_namer: &NodeNamer) -> CluePair {
    fn parse_num(i: &str) -> IResult<&str, i64> {
        let (i, _) = opt(tag("+")).parse(i)?;
        let (i, minus) = opt(tag("-")).parse(i)?;
        let (i, nums) = digit1(i)?;

        let val: i64 = nums.parse().unwrap();

        let val = if minus.is_some() { -val } else { val };

        Ok((i, val))
    }

    fn parse_node_name<'a>(i: &'a str, node_namer: &NodeNamer) -> IResult<&'a str, NodeName> {
        let (i, node) = alpha1(i)?;
        let node_name = node_namer.get_id(node);

        Ok((i, node_name))
    }

    fn parse_at(i: &str) -> IResult<&str, Clue> {
        let (i, _) = tag("at ")(i)?;
        let (i, num1) = parse_num(i)?;
        let (i, _) = tag(",")(i)?;
        let (i, num2) = parse_num(i)?;

        Ok((
            i,
            Clue::At {
                coord: Coordinate { x: num1, y: num2 },
            },
        ))
    }

    fn parse_from<'a>(i: &'a str, node_namer: &NodeNamer) -> IResult<&'a str, Clue> {
        let (i, dx) = parse_num(i)?;
        let (i, _) = tag(",")(i)?;
        let (i, dy) = parse_num(i)?;
        let (i, _) = tag(" from ")(i)?;
        let (i, node_name) = parse_node_name(i, node_namer)?;

        Ok((
            i,
            Clue::From {
                source: node_name,
                difference: Coordinate { x: dx, y: dy },
            },
        ))
    }

    fn parse_between<'a>(i: &'a str, node_namer: &NodeNamer) -> IResult<&'a str, Clue> {
        let (i, _) = tag("between ")(i)?;
        let (i, a) = parse_node_name(i, node_namer)?;
        let (i, _) = tag(" and ")(i)?;
        let (i, b) = parse_node_name(i, node_namer)?;

        Ok((i, Clue::Between { a, b }))
    }

    fn helper<'a>(i: &'a str, node_namer: &NodeNamer) -> IResult<&'a str, CluePair> {
        let (i, node_name) = parse_node_name(i, node_namer)?;
        let (i, _) = tag(" is ")(i)?;
        let (i, clue) = alt((
            parse_at,
            |line| parse_between(line, node_namer),
            |line| parse_from(line, node_namer),
        ))
        .parse(i)?;
        let (_, _) = eof(i)?;

        Ok(("", CluePair(node_name, clue)))
    }

    helper(line.trim(), node_namer).unwrap().1
}

#[derive(Eq, PartialEq, Debug)]
struct CluePair(NodeName, Clue);

impl Add for &Coordinate {
    type Output = Coordinate;

    fn add(self, rhs: Self) -> Self::Output {
        Coordinate {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for &Coordinate {
    type Output = Coordinate;

    fn sub(self, rhs: Self) -> Self::Output {
        Coordinate {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

struct NodeNamer {
    lookup: Arc<Mutex<HashMap<String, NodeName>>>,
}

impl NodeNamer {
    fn new() -> Self {
        Self {
            lookup: Default::default(),
        }
    }

    fn get_id(&self, name: &str) -> NodeName {
        let mut lookup = self.lookup.lock().unwrap();
        if let Some(id) = lookup.get(name) {
            return *id;
        }
        let id = NodeName(lookup.len());
        lookup.insert(name.to_string(), id);
        id
    }

    fn num_vars(&self) -> usize {
        self.lookup.lock().unwrap().len()
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
struct NodeName(usize);

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
struct Coordinate {
    x: i64,
    y: i64,
}

#[cfg(test)]
mod tests {
    use super::{Clue, CluePair, Coordinate, NodeNamer};

    const TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn parse_test() {
        let namer = NodeNamer::new();
        let actual = super::parse(TEST_INPUT, &namer);
        let expected = vec![
            CluePair(
                namer.get_id("A"),
                Clue::At {
                    coord: Coordinate { x: 10606, y: 13707 },
                },
            ),
            CluePair(
                namer.get_id("B"),
                Clue::From {
                    source: namer.get_id("A"),
                    difference: Coordinate { x: 17, y: -161 },
                },
            ),
            CluePair(
                namer.get_id("C"),
                Clue::From {
                    source: namer.get_id("D"),
                    difference: Coordinate { x: -91, y: 60 },
                },
            ),
            CluePair(
                namer.get_id("E"),
                Clue::At {
                    coord: Coordinate { x: 10379, y: 13888 },
                },
            ),
            CluePair(
                namer.get_id("G"),
                Clue::From {
                    source: namer.get_id("H"),
                    difference: Coordinate { x: 0, y: 0 },
                },
            ),
            CluePair(
                namer.get_id("SHOVEL"),
                Clue::Between {
                    a: namer.get_id("F"),
                    b: namer.get_id("C"),
                },
            ),
            CluePair(
                namer.get_id("F"),
                Clue::At {
                    coord: Coordinate { x: 9960, y: 13817 },
                },
            ),
            CluePair(
                namer.get_id("D"),
                Clue::Between {
                    a: namer.get_id("E"),
                    b: namer.get_id("B"),
                },
            ),
        ];

        assert_eq!(actual, expected);
    }

    #[test]
    fn sample_7a_test() {
        let expected = "10185,13797";
        let actual = super::day_7a_with_input(TEST_INPUT);
        assert_eq!(expected, actual);
    }
}
