const FIXED_INPUT: &str = include_str!("input_3.txt");

pub fn day_3a() -> String {
    day_3a_with_input(FIXED_INPUT).to_string()
}

fn day_3a_with_input(input: &str) -> usize {
    let grid = parse(input);
    let all_trees = all_trees(&grid);

    let mut squares = 0;

    // basically, for each tree, see if it's the upper left corner of a square
    for Point { y, x } in all_trees {
        for x2 in x + 1..grid.width {
            if grid.rows[y][x2] {
                let delta = x2 - x;
                let y2 = y + delta;
                if y2 < grid.height && grid.rows[y2][x] && grid.rows[y2][x2] {
                    squares += 1;
                }
            }
        }
    }

    squares
}

pub fn day_3b() -> String {
    day_3b_with_input(FIXED_INPUT).to_string()
}

fn day_3b_with_input(input: &str) -> u64 {
    let grid = parse(input);
    let all_trees = all_trees(&grid);

    let mut squares = 0;

    // basically, for each tree, see if it's the upper left corner of a square
    // but because of the tilting, this means the next square has to be to the right of it (x2 > x)
    // and not above it (y2 >= y). Every square has exactly one directed edge with this property
    // so this prevents double counting
    for Point { y, x } in all_trees.iter().copied() {
        for Point { y: y2, x: x2 } in all_trees.iter().copied() {
            // get just the other points in the right direction
            if x2 <= x || y2 < y {
                continue;
            }
            // dx and dy are nonnegative by construction, above
            let dx = x2 - x; // x2 = x + dx
            let dy = y2 - y; // y2 = y + dy

            if x2 < dy || y2 + dx >= grid.height {
                continue;
            }

            let x3 = x2 - dy; // x3 = x + dx - dy
            let y3 = y2 + dx; // y3 = y + dy + dx

            if !grid.rows[y3][x3] {
                continue;
            }

            if x3 < dx || y3 < dy {
                continue;
            }

            let x4 = x3 - dx; // x4 = x - dy
            let y4 = y3 - dy; // y4 = y + dx

            if !grid.rows[y4][x4] {
                continue;
            }

            squares += 1;
        }
    }

    squares
}

struct Grid {
    rows: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

fn parse(input: &str) -> Grid {
    let mut rows = Vec::new();
    let mut lines = input.trim().lines();

    let first_line = lines.next().unwrap();

    let first_row: Vec<bool> = first_line
        .trim()
        .chars()
        .map(|c| match c {
            '.' => false,
            '#' => true,
            other => panic!("Bad input {other}"),
        })
        .collect();

    let width = first_row.len();

    rows.push(first_row);

    for line in lines {
        let row: Vec<bool> = line
            .trim()
            .chars()
            .map(|c| match c {
                '.' => false,
                '#' => true,
                other => panic!("Bad input {other}"),
            })
            .collect();

        if row.len() != width {
            panic!("Inconsistent row length");
        }

        rows.push(row);
    }

    let height = rows.len();

    Grid {
        rows,
        width,
        height,
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, Hash)]
struct Point {
    x: usize,
    y: usize,
}

fn all_trees(grid: &Grid) -> Vec<Point> {
    let mut out = Vec::new();
    for (y, row) in grid.rows.iter().enumerate() {
        for (x, is_tree) in row.iter().copied().enumerate() {
            if is_tree {
                out.push(Point { y, x });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_a_1() {
        let inputs = [
            "#...#
.....
.....
.....
#...#",
            ".#..#
.....
.....
.#..#
.....",
            ".....
.....
.##..
.##..
.....",
            "#.###
.##.#
##.##
.#.#.
.##.#",
        ];

        for input in inputs {
            assert_eq!(super::day_3a_with_input(input), 1);
        }
    }

    #[test]
    fn test_a_2() {
        let inputs = [
            "#..#
.##.
.##.
#..#",
            "#...#
.....
..#.#
.....
#.#.#",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            ".##..
.##.#
.....
#.##.
..##.",
        ];

        for input in inputs {
            assert_eq!(super::day_3a_with_input(input), 2);
        }
    }

    #[test]
    fn test_a_larger() {
        assert_eq!(
            5,
            super::day_3a_with_input(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )
        );

        assert_eq!(
            30,
            super::day_3a_with_input(
                "#####
#####
#####
#####
#####"
            )
        );
    }

    #[test]
    fn test_b_1() {
        let inputs = [
            "#...#
.....
.....
.....
#...#",
            ".#...
....#
.....
#....
...#.",
            "..#..
.....
#...#
.....
..#..",
            "....#..
.......
#......
.......
......#
.......
..#....",
        ];

        for input in inputs {
            assert_eq!(super::day_3b_with_input(input), 1);
        }
    }

    #[test]
    fn test_b_6() {
        let inputs = [
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        ];

        for input in inputs {
            assert_eq!(super::day_3b_with_input(input), 6);
        }
    }

    #[test]
    fn test_b_larger() {
        assert_eq!(
            5,
            super::day_3b_with_input(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
        );

        assert_eq!(
            196,
            super::day_3b_with_input(
                "#######
#######
#######
#######
#######
#######
#######"
            )
        );
    }
}
