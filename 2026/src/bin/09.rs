use ndarray::{Array2, ArrayView2};
use std::collections::{HashMap, HashSet};

fn parse(input: &str) -> Array2<char> {
    let input_vec: Vec<_> = input.split_whitespace().collect();
    let rows = input_vec.len();
    let cols = input_vec[0].chars().count();
    Array2::from_shape_vec(
        (rows, cols),
        input_vec
            .iter()
            .flat_map(|&l| l.chars())
            .collect::<Vec<char>>(),
    )
    .unwrap()
}

/// Directed graph over mainboard grid. Each node has at most 2 neighbors
#[derive(Clone)]
struct MainboardGraph {
    edges: HashMap<[usize; 2], Option<Vec<[usize; 2]>>>,
    rows: usize,
    cols: usize,
}

impl MainboardGraph {
    const ABOVE: [isize; 2] = [-1, 0];
    const BELOW: [isize; 2] = [1, 0];
    const LEFT: [isize; 2] = [0, -1];
    const RIGHT: [isize; 2] = [0, 1];
    const DIRS: [[isize; 2]; 4] = [Self::ABOVE, Self::BELOW, Self::LEFT, Self::RIGHT];

    const TILE_MAP: [(char, &'static [[isize; 2]]); 6] = [
        ('|', &[Self::ABOVE, Self::BELOW]),
        ('-', &[Self::LEFT, Self::RIGHT]),
        ('F', &[Self::BELOW, Self::RIGHT]),
        ('7', &[Self::BELOW, Self::LEFT]),
        ('L', &[Self::ABOVE, Self::RIGHT]),
        ('J', &[Self::ABOVE, Self::LEFT]),
    ];

    fn nodes(&self) -> Vec<[usize; 2]> {
        let mut nodes: Vec<_> = self.edges.keys().copied().collect();
        // sorting is very important for DFS perf
        nodes.sort();
        nodes
    }

    fn shift(&self, [i, j]: [usize; 2], [di, dj]: [isize; 2]) -> Option<[usize; 2]> {
        let (i, j) = (i.checked_add_signed(di)?, j.checked_add_signed(dj)?);
        (i < self.rows && j < self.cols).then_some([i, j])
    }

    fn is_damaged(&self, x: [usize; 2]) -> bool {
        matches!(self.edges.get(&x), Some(None))
    }

    /// Valid cells adjacent to `x`
    fn adjacents(&self, x: [usize; 2]) -> Vec<[usize; 2]> {
        Self::DIRS
            .into_iter()
            .filter_map(|d| self.shift(x, d))
            .filter(|n| self.edges.contains_key(n))
            .collect()
    }

    fn neighbors(&self, x: [usize; 2]) -> &[[usize; 2]] {
        self.edges
            .get(&x)
            .and_then(|nbrs| nbrs.as_deref())
            .unwrap_or(&[])
    }

    // {a in adj(x) | x in nbr(a)}
    fn friendly_adjacents(&self, x: [usize; 2]) -> Vec<[usize; 2]> {
        let mut adjacents = self.adjacents(x);
        adjacents.retain(|&y| self.neighbors(y).contains(&x));
        adjacents
    }

    // {a in adj(x) | x in nbr(a) or a is damaged}
    fn friendly_or_damaged_adjacents(&self, x: [usize; 2]) -> Vec<[usize; 2]> {
        let mut adjacents = self.adjacents(x);
        adjacents.retain(|&y| self.is_damaged(y) || self.neighbors(y).contains(&x));
        adjacents
    }

    // Candidate neighbors for a node, these must satisfy
    // 1. Every neighbors is friendly or damanged
    // 2. Friendly adjacents must be neighbors
    // In other words friendly adjacents ⊆ neighbors ⊆ friendly-or-damaged adjacents
    fn candidate_neighbors(&self, x: [usize; 2]) -> Vec<Vec<[usize; 2]>> {
        let (lo, hi) = (
            self.friendly_adjacents(x),
            self.friendly_or_damaged_adjacents(x),
        );
        Self::TILE_MAP
            .iter()
            .filter_map(|&(_, dirs)| {
                let shape: Vec<_> = dirs
                    .iter()
                    .map(|&d| self.shift(x, d))
                    .collect::<Option<_>>()?;
                (lo.iter().all(|n| shape.contains(n)) && shape.iter().all(|n| hi.contains(n)))
                    .then_some(shape)
            })
            .collect()
    }

    /// Whether some closed loop of resolved traces covers fewer than all the nodes. Such a loop
    /// can never be extended, so the mainboard can't end up as a single loop.
    fn has_premature_loop(&self) -> bool {
        let total = self.edges.len();
        let mut seen = HashSet::new();
        for start in self.nodes() {
            if self.is_damaged(start) || !seen.insert(start) {
                continue;
            }
            let Some(mut cur) = self.neighbors(start).first().copied() else {
                continue;
            };
            // Every trace has 2 neighbors, so walking out the side we didn't come from is forced
            let (mut prev, mut len) = (start, 1);
            while cur != start && !self.is_damaged(cur) && seen.insert(cur) {
                let Some(next) = self.neighbors(cur).iter().copied().find(|&n| n != prev) else {
                    break;
                };
                (prev, cur, len) = (cur, next, len + 1);
            }
            if cur == start && len < total {
                return true;
            }
        }
        false
    }

    fn from_grid(arr: ArrayView2<char>) -> Self {
        let (rows, cols) = arr.dim();
        let mut g = Self {
            rows,
            cols,
            edges: HashMap::new(),
        };
        for ((i, j), &c) in arr.indexed_iter() {
            if c == '.' {
                g.edges.insert([i, j], None);
            } else if let Some((_, dirs)) = Self::TILE_MAP.iter().find(|&&(t, _)| t == c) {
                let neighbors = dirs.iter().filter_map(|&d| g.shift([i, j], d));
                g.edges.insert([i, j], Some(neighbors.collect()));
            }
        }
        g
    }

    fn to_grid(&self) -> Array2<char> {
        Array2::from_shape_fn((self.rows, self.cols), |(i, j)| {
            let x = [i, j];
            match self.edges.get(&x) {
                None => return '#',
                Some(None) => return '.',
                Some(Some(_)) => {}
            }
            let offsets: Vec<[isize; 2]> = self
                .neighbors(x)
                .iter()
                .map(|n| [n[0] as isize - i as isize, n[1] as isize - j as isize])
                .collect();
            Self::TILE_MAP
                .iter()
                .find(|&&(_, d)| d.len() == offsets.len() && d.iter().all(|o| offsets.contains(o)))
                .unwrap_or_else(|| panic!("invalid neighbors at {x:?}: {:?}", self.neighbors(x)))
                .0
        })
    }
}

/// Fill in damaged mainboard tiles in a loop:
/// Returns `None` if some damaged tile has no candidates, i.e. the mainboard is contradictory.
fn deduce(mut g: MainboardGraph) -> Option<MainboardGraph> {
    loop {
        let mut edits = 0;
        for x in g.nodes() {
            if !g.is_damaged(x) {
                continue;
            }
            let candidates = g.candidate_neighbors(x);
            if candidates.is_empty() {
                return None;
            }
            if let Ok([neighbors]) = <[_; 1]>::try_from(candidates) {
                g.edges.insert(x, Some(neighbors));
                edits += 1;
            }
        }

        if edits == 0 {
            return Some(g);
        }
    }
}

/// Solves the mainboard sudoku style: deduce, then branch on the damaged tile with the fewest
/// candidates and recurse on each, backtracking on contradictions and on closed loops that don't
/// cover every trace. Returns the first solution.
fn solve(g: MainboardGraph) -> Option<MainboardGraph> {
    let g = deduce(g)?;
    if g.has_premature_loop() {
        return None;
    }
    let branch = (g.nodes().into_iter())
        .filter(|&x| g.is_damaged(x))
        .map(|x| (x, g.candidate_neighbors(x)))
        .min_by_key(|(_, candidates)| candidates.len());
    // Nothing damaged is left, so this is a solution
    let Some((x, candidates)) = branch else {
        return Some(g);
    };
    candidates.into_iter().find_map(|neighbors| {
        let mut next = g.clone();
        next.edges.insert(x, Some(neighbors));
        solve(next)
    })
}

fn cost(arr: ArrayView2<char>) -> u64 {
    let mut cost: u64 = 0;
    for ((i, j), c) in arr.indexed_iter() {
        let position_factor = (1 + i + 1000 * j) as u64;
        let multiplier = match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            '.' | '#' => 0,
            _ => panic!("unexpected tile {c:?} at ({i}, {j})"),
        };
        cost += multiplier * position_factor;
    }
    cost
}

fn part1(input: &str) -> u64 {
    let g = MainboardGraph::from_grid(parse(input).view());
    cost(deduce(g).expect("contradictory mainboard").to_grid().view())
}

fn part2(input: &str) -> u64 {
    let g = MainboardGraph::from_grid(parse(input).view());
    let solved = solve(g).expect("no solution");
    cost(solved.to_grid().view())
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
    eprintln!("({:?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // (input, deduced mainboard, cost of the deduced mainboard)
    const EXAMPLES_P1: &[(&str, &str, u64)] = &[
        (
            indoc! {"
                F-7
                |#|
                L-J
            "},
            indoc! {"
                F-7
                |#|
                L-J
            "},
            50104,
        ),
        (
            indoc! {"
                ...#..
                ......
                F...F.
                L..7..
                ......
                ...#..
            "},
            indoc! {"
                F-7#F7
                L.....
                F..JF.
                L..7..
                F.....
                L-J#LJ
            "},
            290521,
        ),
        (
            indoc! {"
                ..........
                .|.F..|...
                ..|....-..
                ...L.F-..J
                L...#...-.
                .....-...|
                ..7#L..|..
                |.........
                ..||..-.-.
                ..........
            "},
            indoc! {"
                F7F-.....7
                |||F..|L..
                ..||FJL-..
                ...LJF-..J
                L..7#L..-7
                F..JF-.F7|
                |F7#L..|||
                |||F...JLJ
                ||||..---7
                LJLJL----J
            "},
            1853455,
        ),
    ];

    // (deduced mainboard, solved mainboard, cost of the solved mainboard)
    const EXAMPLES_P2: &[(&str, &str, u64)] = &[
        (
            indoc! {"
                F-7#F7
                L.....
                F..JF.
                L..7..
                F.....
                L-J#LJ
            "},
            indoc! {"
                F-7#F7
                L7|FJ|
                FJLJFJ
                L7F7L7
                FJ|L7|
                L-J#LJ
            "},
            662985,
        ),
        (
            indoc! {"
                F7F-.....7
                |||F..|L..
                ..||FJL-..
                ...LJF-..J
                L..7#L..-7
                F..JF-.F7|
                |F7#L..|||
                |||F...JLJ
                ||||..---7
                LJLJL----J
            "},
            indoc! {"
                F7F-7F7F-7
                |||FJ||L7|
                ||||FJL-J|
                |LJLJF---J
                L--7#L---7
                F--JF-7F7|
                |F7#L7||||
                |||F7|LJLJ
                |||||L---7
                LJLJL----J
            "},
            2663193,
        ),
    ];

    #[test]
    fn candidate_neighbors() {
        // A lone corner can only be `F`.
        let g = MainboardGraph::from_grid(parse("..\n..").view());
        assert_eq!(g.candidate_neighbors([0, 0]), vec![vec![[1, 0], [0, 1]]]);
        // The `F` points right at [0, 1], so it must connect back left, which leaves only `7`.
        let g = MainboardGraph::from_grid(parse("F.\n..").view());
        assert_eq!(g.candidate_neighbors([0, 1]), vec![vec![[1, 1], [0, 0]]]);
        // Every adjacent is a resolved trace that doesn't point at the center.
        let g = MainboardGraph::from_grid(parse("F-7\n|.|\nL-J").view());
        assert!(g.candidate_neighbors([1, 1]).is_empty());
    }

    #[test]
    fn graph_roundtrip() {
        let arr = parse("F-7\n|.|\nL-J\n#.#");
        let graph = MainboardGraph::from_grid(arr.view());
        assert_eq!(graph.neighbors([0, 0]), [[1, 0], [0, 1]]);
        assert!(graph.is_damaged([1, 1]));
        assert!(!graph.is_damaged([3, 0]));
        assert!(!graph.edges.contains_key(&[3, 0]));
        assert_eq!(graph.to_grid(), arr);
    }

    #[test]
    fn solve_fills_all_damaged_traces() {
        for &(input, expected, _) in EXAMPLES_P2 {
            let g = MainboardGraph::from_grid(parse(input).view());
            let solved = solve(g).expect("no solution");
            assert_eq!(solved.to_grid(), parse(expected), "input: {input:?}");
        }
    }

    #[test]
    fn deduce_fills_damaged_traces() {
        for &(input, expected, _) in EXAMPLES_P1 {
            let graph = MainboardGraph::from_grid(parse(input).view());
            let deduced = deduce(graph).expect("contradictory mainboard");
            assert_eq!(deduced.to_grid(), parse(expected), "input: {input:?}");
        }
    }

    #[test]
    fn p1() {
        for &(input, _, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn p2() {
        for &(input, _, expected) in EXAMPLES_P2 {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }
}
