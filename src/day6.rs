use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::combinator::eof;
use nom::multi::separated_list1;
use nom::{IResult, Parser};
use std::collections::{HashMap, HashSet};

const FIXED_INPUT: &str = include_str!("input_6.txt");

pub fn day_6a() -> String {
    day_6a_with_input(FIXED_INPUT).to_string()
}

fn day_6a_with_input(input: &str) -> usize {
    let grid = parse(input);

    // idea: identify corners and edges because they have fewer connections (as the layout
    // is a perfect square grid). These are layer 0. Then all their connections (if not in a
    // previous layer) are layer 1, and their connections are layer 2, and so on; the exact center
    // is the unique node with the highest layer
    let node_layers = find_layers(&grid);
    node_layers
        .into_iter()
        .max_by_key(|(_node, layer)| *layer)
        .unwrap()
        .0
}

pub fn day_6b() -> String {
    day_6b_with_input(FIXED_INPUT, (47, 30), (29, 59), (56, 35), 2026)
}

fn day_6b_with_input(
    input: &str,
    coordinate_one: (isize, isize),
    coordinate_two: (isize, isize),
    coordinate_three: (isize, isize),
    desired_coordinate: usize,
) -> String {
    struct GridAllocation {
        layout: Vec<Vec<usize>>,
        // node -> (x, y)
        back_lookup: HashMap<usize, (isize, isize)>,
        is_allocated: HashSet<usize>,
    }

    impl GridAllocation {
        fn new(width: usize) -> Self {
            GridAllocation {
                layout: vec![vec![0; width]; width],
                back_lookup: HashMap::new(),
                is_allocated: HashSet::new(),
            }
        }

        fn allocate(&mut self, node: usize, y: usize, x: usize) {
            if !self.is_allocated.insert(node) {
                panic!("Node placed twice");
            }

            self.layout[y][x] = node;
            self.back_lookup.insert(node, (x as isize, y as isize));
        }
    }

    let grid = parse(input);

    let num_nodes = grid.nodes.len();
    assert_eq!(num_nodes % 2, 1, "Grid should have odd width");
    let width = num_nodes.isqrt();
    assert_eq!(width * width, num_nodes, "Grid should be a square");

    // Idea here is there are only eight possible orientations: pick any of the corners
    // as the "upper left" corner, then either of its connections as the beginning of the top
    // edge, then that's ... it.
    // After that, just build the entire grid (we can figure out the dimensions in advance)
    // using the layers as above (the layer assignment from part A will make this work out; build
    // the edges iteratively). Finally, once we have the grid, we just need to assign coordinates
    // for the nodes; we can assign one for ID 1, then everything else is determined. If the
    // coordinates check out for the other two IDs, the setup is right, and we're done.
    let mut corners = Vec::new();
    let mut layer_zero = HashSet::new();
    for node in grid.nodes.iter().copied() {
        let num_edges = grid.edges.get(&node).unwrap().len();
        if num_edges < 4 {
            layer_zero.insert(node);
            if num_edges == 2 {
                corners.push(node);
            }
        }
    }
    let corners = corners;
    let layer_zero = layer_zero;

    // TODO perf: this probably takes no time at all, but if it did, we could do one layout instead
    //            of eight, and just do some transformations (reflections and rotations) to see
    //            if the coordinates work out
    for upper_left_corner in corners {
        let edges = grid.edges.get(&upper_left_corner).unwrap();
        assert_eq!(edges.len(), 2);

        for upper_edge in edges.iter().copied() {
            let mut allocation = GridAllocation::new(width);

            allocation.allocate(upper_left_corner, 0, 0);
            allocation.allocate(upper_edge, 0, 1);

            // now travel along the top edge, putting layer 0 connections in until we hit the end
            let mut prev_edge_piece = upper_left_corner;
            let mut this_edge_piece = upper_edge;
            for x in 2..width {
                let next_top_edge = grid
                    .edges
                    .get(&this_edge_piece)
                    .unwrap()
                    .iter()
                    .copied()
                    .find(|n| layer_zero.contains(n) && *n != prev_edge_piece)
                    .unwrap();

                allocation.allocate(next_top_edge, 0, x);

                prev_edge_piece = this_edge_piece;
                this_edge_piece = next_top_edge;
            }

            // now we can do the rest of the rows sequentially by the previous row, without looking
            // at layers anymore
            for y in 1..width {
                for x in 0..width {
                    let upper_neighbor = allocation.layout[y - 1][x];
                    let this_cell = grid
                        .edges
                        .get(&upper_neighbor)
                        .unwrap()
                        .iter()
                        .copied()
                        .find(|s| !allocation.is_allocated.contains(s))
                        .unwrap();
                    allocation.allocate(this_cell, y, x);
                }
            }

            let one_pos = allocation.back_lookup.get(&1).copied().unwrap();
            let two_pos = allocation.back_lookup.get(&2).copied().unwrap();
            let three_pos = allocation.back_lookup.get(&3).copied().unwrap();

            let dx = coordinate_one.0 - one_pos.0;
            let dy = coordinate_one.1 - one_pos.1;

            if two_pos.0 + dx != coordinate_two.0
                || two_pos.1 + dy != coordinate_two.1
                || three_pos.0 + dx != coordinate_three.0
                || three_pos.1 + dy != coordinate_three.1
            {
                continue;
            }

            let target_pos = allocation
                .back_lookup
                .get(&desired_coordinate)
                .copied()
                .unwrap();
            return format!("{},{}", target_pos.0 + dx, target_pos.1 + dy);
        }
    }

    unimplemented!()
}

// Returns a map from node id to the layer the node lives in (0 being the outer corners and edges,
// 1 being the next layer in, and so on)
fn find_layers(grid: &Grid) -> HashMap<usize, usize> {
    let mut seen_layers: HashMap<usize, usize> = HashMap::new();
    let mut to_process: Vec<usize> = Vec::new();

    for n in grid.nodes.iter().copied() {
        if grid.edges.get(&n).unwrap().len() < 4 {
            to_process.push(n);
            seen_layers.insert(n, 0);
        }
    }

    let mut next_layer = 1;

    while !to_process.is_empty() {
        let mut next_to_process = Vec::new();

        for n in to_process {
            for c in grid.edges.get(&n).unwrap().iter().copied() {
                if seen_layers.contains_key(&c) {
                    continue;
                }

                seen_layers.insert(c, next_layer);
                next_to_process.push(c);
            }
        }

        next_layer += 1;
        to_process = next_to_process;
    }

    seen_layers
}

#[derive(Eq, PartialEq, Debug)]
struct Grid {
    nodes: HashSet<usize>,
    edges: HashMap<usize, HashSet<usize>>,
}

fn parse(input: &str) -> Grid {
    struct ParseLine {
        node: usize,
        connections: Vec<usize>,
    }

    fn parse_line(line: &str) -> ParseLine {
        fn helper(s: &str) -> IResult<&str, ParseLine> {
            let (s, node) = digit1(s)?;
            let (s, _) = tag("-")(s)?;
            let (s, num_list) = separated_list1(tag(","), digit1).parse(s)?;
            let (_, _) = eof(s)?;

            let node: usize = node.parse().unwrap();
            let connections: Vec<usize> = num_list
                .into_iter()
                .map(|s| s.parse::<usize>().unwrap())
                .collect();

            Ok(("", ParseLine { node, connections }))
        }

        helper(line).unwrap().1
    }

    let mut nodes = HashSet::new();
    let mut edges: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.trim().lines().map(str::trim) {
        let parsed = parse_line(line);
        nodes.insert(parsed.node);
        for c in parsed.connections {
            nodes.insert(c);
            edges.entry(parsed.node).or_default().insert(c);
            edges.entry(c).or_default().insert(parsed.node);
        }
    }

    Grid { nodes, edges }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::hash::Hash;

    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    fn set<T: Copy + Hash + Eq + PartialEq>(arr: &[T]) -> HashSet<T> {
        let mut s = HashSet::new();
        for t in arr.iter().copied() {
            s.insert(t);
        }
        s
    }

    fn map<K: Hash + Eq + PartialEq, V>(pairs: Vec<(K, V)>) -> HashMap<K, V> {
        let mut s = HashMap::new();
        for (k, v) in pairs {
            s.insert(k, v);
        }
        s
    }

    #[test]
    fn parse_test() {
        let actual = super::parse(TEST_INPUT);
        let expected = super::Grid {
            nodes: set(&[1, 2, 3, 4, 5, 6, 7, 8, 9]),
            edges: map(vec![
                (1, set(&[3, 4, 6])),
                (2, set(&[5, 9])),
                (3, set(&[1, 8])),
                (4, set(&[1, 9])),
                (5, set(&[2, 6, 7])),
                (6, set(&[1, 5, 8, 9])),
                (7, set(&[5, 8])),
                (8, set(&[3, 6, 7])),
                (9, set(&[2, 4, 6])),
            ]),
        };
        assert_eq!(actual, expected)
    }

    #[test]
    fn sample_6a_test() {
        let expected = 6;
        let actual = super::day_6a_with_input(TEST_INPUT);
        assert_eq!(expected, actual);
    }

    #[test]
    fn sample_6b_test() {
        let expected = "12,22";
        let actual = super::day_6b_with_input(TEST_INPUT, (11, 20), (10, 22), (12, 20), 7);
        assert_eq!(expected, actual);
    }
}
