use ndarray::{Array2, ArrayView2, s};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::hash::Hash;

fn parse(input: &str) -> Vec<Array2<char>> {
    input
        .split("\n\n")
        .map(|block| {
            let block_vec: Vec<_> = block.split_whitespace().collect();
            let rows = block_vec.len();
            let cols = block_vec[0].chars().count();
            Array2::from_shape_vec(
                (rows, cols),
                block_vec
                    .iter()
                    .flat_map(|&l| l.chars())
                    .collect::<Vec<char>>(),
            )
            .unwrap()
        })
        .collect()
}

/// Splits the grid at every column made entirely of `#`
fn split<'a>(arr: ArrayView2<'a, char>) -> Vec<ArrayView2<'a, char>> {
    let is_wall = |j| arr.column(j).iter().all(|&c| c == '#');
    let mut parts = Vec::new();
    let mut start = 0;
    for j in 0..=arr.ncols() {
        if j == arr.ncols() || is_wall(j) {
            if j > start {
                parts.push(arr.slice_move(s![.., start..j]));
            }
            start = j + 1;
        }
    }
    parts
}

type Pos = [u8; 2];
struct AdjMap(HashMap<Pos, Vec<Pos>>);

fn to_graph(arr: ArrayView2<char>) -> AdjMap {
    const DIRS: [[i8; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
    let is_open = |c: char| matches!(c, '@' | 'S' | '.');
    let mut g = HashMap::new();
    for ((i, j), &c) in arr.indexed_iter() {
        if !is_open(c) {
            continue;
        }
        let (i, j) = (i as u8, j as u8);
        let neighbors = DIRS
            .into_iter()
            .filter_map(|[di, dj]| Some([i.checked_add_signed(di)?, j.checked_add_signed(dj)?]))
            .filter(|&[a, b]| {
                arr.get((a as usize, b as usize))
                    .is_some_and(|&n| is_open(n))
            })
            .collect();
        g.insert([i, j], neighbors);
    }
    AdjMap(g)
}

fn get_robots_and_shelters(arr: ArrayView2<char>) -> Vec<(Pos, Pos)> {
    let positions = |target| {
        (arr.indexed_iter())
            .filter(move |&(_, &c)| c == target)
            .map(|((i, j), _)| [i as u8, j as u8])
    };
    // Because of the index order + puzzle construction we freely get that robots[i] must go to shelters[i]
    positions('@').zip(positions('S')).collect()
}

trait Graph {
    type Node;

    fn nbrs(&self, x: Self::Node) -> impl Iterator<Item = Self::Node>;
}

impl Graph for AdjMap {
    type Node = Pos;

    fn nbrs(&self, x: Pos) -> impl Iterator<Item = Pos> {
        self.0[&x].iter().copied()
    }
}

struct ProductAdjMap {
    maps: Vec<AdjMap>,
}

impl Graph for ProductAdjMap {
    type Node = Vec<Pos>;

    /// Moves every position one step in the same direction.
    /// A position blocked in that direction stays where it is.
    fn nbrs(&self, x: Vec<Pos>) -> impl Iterator<Item = Vec<Pos>> {
        const DIRS: [[i8; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];
        DIRS.into_iter().map(move |[di, dj]| {
            x.iter()
                .zip(&self.maps)
                .map(|(&[i, j], g)| {
                    let moved = || Some([i.checked_add_signed(di)?, j.checked_add_signed(dj)?]);
                    moved()
                        .filter(|m| g.0[&[i, j]].contains(m))
                        .unwrap_or([i, j])
                })
                .collect()
        })
    }
}

/// Shortest distance from `src` to every node reachable from it
fn distances<G: Graph>(g: &G, src: G::Node) -> HashMap<G::Node, u64>
where
    G::Node: Clone + Eq + Hash,
{
    let mut dist = HashMap::new();
    dist.insert(src.clone(), 0);
    let mut queue = VecDeque::from([src]);
    while let Some(x) = queue.pop_front() {
        let d = dist[&x];
        for n in g.nbrs(x) {
            if !dist.contains_key(&n) {
                dist.insert(n.clone(), d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

/// A* impl where h is admissable (h(n) <= d(n, end)) and consistent (satisfies triangle inequality)
fn astar<G: Graph>(g: &G, start: G::Node, end: G::Node, h: impl Fn(&G::Node) -> u64) -> u64
where
    G::Node: Clone + Eq + Hash + Ord,
{
    let mut best = HashMap::new();
    best.insert(start.clone(), 0);
    // Ordered by f = dist + h
    let mut heap = BinaryHeap::from([Reverse((h(&start), 0, start))]);
    while let Some(Reverse((_, dist, pos))) = heap.pop() {
        if pos == end {
            return dist;
        }
        if best[&pos] < dist {
            continue;
        }
        for nbr in g.nbrs(pos) {
            if best.get(&nbr).is_none_or(|&b| dist + 1 < b) {
                best.insert(nbr.clone(), dist + 1);
                heap.push(Reverse((dist + 1 + h(&nbr), dist + 1, nbr)));
            }
        }
    }
    0
}

fn part1(input: &str) -> u64 {
    let arrs = parse(input);
    let mut p: u64 = 1;
    for arr in arrs {
        let g = to_graph(arr.view());
        let rs_pairs = get_robots_and_shelters(arr.view());
        let mut steps: u64 = 0;
        for (r, s) in rs_pairs {
            steps += distances(&g, r)[&s];
        }
        p *= steps;
    }
    p
}

fn part2(input: &str) -> u64 {
    let mut p: u64 = 1;
    for arr in parse(input) {
        let components = split(arr.view());
        let maps: Vec<_> = components.iter().copied().map(to_graph).collect();
        // Each connected component has one robot and one shelter
        let (robots, shelters): (Vec<_>, Vec<_>) = (components.iter().copied())
            .flat_map(get_robots_and_shelters)
            .unzip();
        // Heuristic: At location x in the product graph let h(x) = max_i d(x[i], shelter).
        // It will take at least this many moves for x[i] to reach the shelter so it's a lower
        // bound. It also satisfies triangle inequality since it changes by 1 at a time.
        let dists: Vec<_> = maps
            .iter()
            .zip(&shelters)
            .map(|(g, &s)| distances(g, s))
            .collect();
        let h = |x: &Vec<Pos>| x.iter().zip(&dists).map(|(pos, d)| d[pos]).max().unwrap();
        let steps = astar(&ProductAdjMap { maps }, robots, shelters, h);
        p *= steps;
    }
    p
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

    // (input, part 1 expected, part 2 expected)
    const EXAMPLES: &[(&str, u64, u64)] = &[
        (
            indoc! {"
                ###################
                #@#...#@....#@....#
                #.#.#.#.###.#.#####
                #...#.#.#.#.#.#...#
                #.#####.#.#.#.#.#.#
                #....S#...#S#...#S#
                ###################
            "},
            28,
            21,
        ),
        (
            indoc! {"
                #########################
                #@..#.#@....#@..#.#@....#
                #.###.#.#####.#.#.#####.#
                #.....#.#...#.#.#.#.#...#
                #####.#.#.###.###.#.#.###
                #....S#....S#....S#....S#
                #########################
            "},
            36,
            16,
        ),
        (
            indoc! {"
                #########################
                #@..#...#@....#.#@......#
                #.#.#.#.#.#####.#.#.#####
                #.#...#.#.#.....#.#.....#
                #.#######.#.###.#.#####.#
                #...#...#.#...#.#.#...#.#
                #.#.#.###.###.#.#.###.#.#
                #.#....S#.....#S#...#..S#
                #########################
            "},
            48,
            34,
        ),
        (
            indoc! {"
                ###################
                #@#...#@....#@....#
                #.#.#.#.###.#.#####
                #...#.#.#.#.#.#...#
                #.#####.#.#.#.#.#.#
                #....S#...#S#...#S#
                ###################

                #########################
                #@..#.#@....#@..#.#@....#
                #.###.#.#####.#.#.#####.#
                #.....#.#...#.#.#.#.#...#
                #####.#.#.###.###.#.#.###
                #....S#....S#....S#....S#
                #########################

                #########################
                #@..#...#@....#.#@......#
                #.#.#.#.#.#####.#.#.#####
                #.#...#.#.#.....#.#.....#
                #.#######.#.###.#.#####.#
                #...#...#.#...#.#.#...#.#
                #.#.#.###.###.#.#.###.#.#
                #.#....S#.....#S#...#..S#
                #########################
            "},
            48384,
            11424,
        ),
    ];

    #[test]
    fn p1() {
        for &(input, expected, _) in EXAMPLES {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn p2() {
        for &(input, _, expected) in EXAMPLES {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }

    /// Large case: 12 components, so the product state space is huge
    #[test]
    fn p2_big() {
        let input = indoc! {"
            #########################################################################
            #@....#@....#@#.#.#@....#@#...#@#...#@....#@#...#@#...#@....#@....#@....#
            #####.#.###.#.#.#.###.###.###.#.###.#.#####.#.#.#.#.#.#.###.#####.#.#.###
            #...#.#.#.#.#...#.#.#...#.....#...#.#.#...#.#.#.#...#.#...#.#...#.#.#...#
            #.#.#.#.#.#.#.###.#.###.#.#####.#.#.#.#.#.#.#.#.#####.#.#.#####.#.#.###.#
            #.#..S#.#..S#....S#....S#....S#.#..S#...#S#...#S#....S#.#..S#....S#...#S#
            #########################################################################
        "};
        part2(input);
    }
}
