use anyhow::{Result, bail, ensure};
use ndarray::{Array2, ArrayView2};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    const ALL: [Side; 4] = [Side::Top, Side::Bottom, Side::Left, Side::Right];

    fn index(self) -> usize {
        self as usize
    }

    /// Row and column step for leaving a room through this side
    fn exit_step(self) -> (isize, isize) {
        match self {
            Side::Top => (-1, 0),
            Side::Bottom => (1, 0),
            Side::Left => (0, -1),
            Side::Right => (0, 1),
        }
    }

    fn boundary(self, n: usize) -> Vec<Idx> {
        match self {
            Side::Top => (0..n).map(|c| (0, c)).collect(),
            Side::Bottom => (0..n).map(|c| (n - 1, c)).collect(),
            Side::Left => (0..n).map(|r| (r, 0)).collect(),
            Side::Right => (0..n).map(|r| (r, n - 1)).collect(),
        }
    }

    fn midpoint(self, n: usize) -> Idx {
        let mid = n / 2;
        match self {
            Side::Top => (0, mid),
            Side::Bottom => (n - 1, mid),
            Side::Left => (mid, 0),
            Side::Right => (mid, n - 1),
        }
    }

    /// The doorway on this boundary of cell `(r, c)`, on a doubled grid where cell `(r, c)` sits at
    /// `(2r + 1, 2c + 1)`. Neighbouring cells share the doorway between them, and the room's outer
    /// doorways lie on row or column 0 or 2n.
    fn doorway_index(self, (r, c): Idx) -> Idx {
        match self {
            Side::Top => (2 * r, 2 * c + 1),
            Side::Bottom => (2 * r + 2, 2 * c + 1),
            Side::Left => (2 * r + 1, 2 * c),
            Side::Right => (2 * r + 1, 2 * c + 2),
        }
    }

    fn outer_doorways_indices(self, n: usize) -> Vec<Idx> {
        self.boundary(n)
            .into_iter()
            .map(|cell| self.doorway_index(cell))
            .collect()
    }
}

type Idx = (usize, usize);
type Costs = [[Option<u64>; 4]; 4];

#[derive(Debug)]
struct Room {
    recursive: Array2<char>,
    mundane: Array2<bool>,
}

fn parse(input: &str) -> HashMap<char, Room> {
    input
        .split("Room \"")
        .skip(1)
        .map(|block| {
            let (name, body) = block.split_once("\":").expect("room header");
            let rows: Vec<&str> = body
                .lines()
                .filter(|line| !line.trim().is_empty())
                .collect();
            let n = rows.len() / 2;
            let recursive = Array2::from_shape_vec(
                (n, n),
                rows[..n].iter().flat_map(|row| row.chars()).collect(),
            )
            .expect("square recursive grid");
            let mundane = Array2::from_shape_vec(
                (n, n),
                rows[n..]
                    .iter()
                    .flat_map(|row| row.chars().map(|ch| ch == '.'))
                    .collect(),
            )
            .expect("square mundane grid");
            let name = name.chars().next().expect("room name");
            (name, Room { recursive, mundane })
        })
        .collect()
}

fn neighbour(n: usize, (r, c): Idx, side: Side) -> Option<Idx> {
    let (dr, dc) = side.exit_step();
    let nr = r.checked_add_signed(dr)?;
    let nc = c.checked_add_signed(dc)?;
    (nr < n && nc < n).then_some((nr, nc))
}

fn mundane_graph(floor: ArrayView2<bool>) -> Graph<Idx> {
    let n = floor.nrows();
    let mut g = Graph::new();
    for (cell, &open) in floor.indexed_iter() {
        if !open {
            continue;
        }
        let edges = Side::ALL
            .into_iter()
            .filter_map(|side| neighbour(n, cell, side))
            .filter(|&next| floor[next])
            .map(|next| (next, 1))
            .collect();
        g.insert(cell, edges);
    }
    g
}

/// Recursive mode: nodes are doorways into and out of cells, an edge's cost is given by lower[X]
fn recursive_graph(recursive: ArrayView2<char>, lower: &HashMap<char, Costs>) -> Graph<Idx> {
    let mut g: Graph<Idx> = Graph::new();
    for (cell, name) in recursive.indexed_iter() {
        let costs = &lower[name];
        for a in Side::ALL {
            for b in Side::ALL {
                if let Some(w) = costs[a.index()][b.index()] {
                    g.entry(a.doorway_index(cell))
                        .or_default()
                        .push((b.doorway_index(cell), w));
                }
            }
        }
    }
    g
}

type Graph<T> = HashMap<T, Vec<(T, u64)>>;

fn dijkstra<T>(g: &Graph<T>, sources: Vec<(T, u64)>) -> HashMap<T, u64>
where
    T: Copy + Eq + Hash + Ord,
{
    let mut dist: HashMap<T, u64> = HashMap::new();
    let mut heap = BinaryHeap::new();
    for (node, d) in sources {
        if dist.get(&node).is_none_or(|&old| d < old) {
            dist.insert(node, d);
            heap.push(Reverse((d, node)));
        }
    }
    while let Some(Reverse((d, node))) = heap.pop() {
        if d > dist[&node] {
            continue;
        }
        for &(next, w) in g.get(&node).into_iter().flatten() {
            let nd = d + w;
            if dist.get(&next).is_none_or(|&old| nd < old) {
                dist.insert(next, nd);
                heap.push(Reverse((nd, next)));
            }
        }
    }
    dist
}

fn compute_costs(g: &Graph<Idx>, openings: impl Fn(Side) -> Vec<Idx>, entry_cost: u64) -> Costs {
    let mut costs = [[None; 4]; 4];
    for entrance in Side::ALL {
        let sources = openings(entrance)
            .into_iter()
            .map(|node| (node, entry_cost))
            .collect();
        let dist = dijkstra(g, sources);
        for exit in Side::ALL {
            if exit != entrance {
                costs[entrance.index()][exit.index()] = openings(exit)
                    .iter()
                    .filter_map(|node| dist.get(node))
                    .min()
                    .copied();
            }
        }
    }
    costs
}

struct Memo {
    rooms: HashMap<char, Room>,
    /// `levels[k][&room]` holds the costs of that room at recursion level `k`
    levels: Vec<HashMap<char, Costs>>,
}

impl Memo {
    /// Parses the rooms and computes level 0, their mundane-mode costs
    fn new(input: &str) -> Self {
        let rooms = parse(input);
        let level0 = rooms
            .iter()
            .map(|(&name, room)| {
                let n = room.mundane.nrows();
                let g = mundane_graph(room.mundane.view());
                let costs = compute_costs(
                    &g,
                    |side| {
                        side.boundary(n)
                            .into_iter()
                            .filter(|&cell| room.mundane[cell])
                            .collect()
                    },
                    1,
                );
                (name, costs)
            })
            .collect();
        Self {
            rooms,
            levels: vec![level0],
        }
    }

    /// Computes levels until `level` is available
    fn extend_to(&mut self, level: usize) {
        while self.levels.len() <= level {
            let lower = self.levels.last().expect("level 0 is always present");
            let next = self
                .rooms
                .iter()
                .map(|(&name, room)| {
                    let n = room.recursive.nrows();
                    let g = recursive_graph(room.recursive.view(), lower);
                    let costs = compute_costs(&g, |side| side.outer_doorways_indices(n), 0);
                    (name, costs)
                })
                .collect();
            self.levels.push(next);
        }
    }

    fn cost(&self, room: char, level: usize, entrance: Side, exit: Side) -> Option<u64> {
        self.levels[level][&room][entrance.index()][exit.index()]
    }

    fn connects(&self, room: char, level: usize, a: Side, b: Side) -> bool {
        self.cost(room, level, a, b).is_some()
    }

    /// Whether every room has the same shape at `level` and `level + 1`
    fn shapes_settled(&self, level: usize) -> bool {
        self.rooms.keys().all(|&name| {
            Side::ALL.into_iter().all(|a| {
                Side::ALL.into_iter().all(|b| {
                    self.connects(name, level, a, b) == self.connects(name, level + 1, a, b)
                })
            })
        })
    }
}

fn part1(input: &str, level: usize) -> u64 {
    let mut memo = Memo::new(input);
    memo.extend_to(level);
    memo.cost('T', level, Side::Left, Side::Right)
        .expect("no route from left to right")
        - 1
}

/// The first off-center doorway on `room`'s outer boundary that reaches any other outer doorway,
/// when each cell of its recursive grid has the given lower-level costs
fn off_center_route(room: &Room, lower: &HashMap<char, Costs>) -> Option<(Idx, Side)> {
    let n = room.recursive.nrows();
    let g = recursive_graph(room.recursive.view(), lower);
    // On the doubled grid, outer doorways are exactly those on row or column 0 or 2n
    let is_outer = |(r, c): Idx| r == 0 || c == 0 || r == 2 * n || c == 2 * n;
    Side::ALL
        .into_iter()
        .flat_map(|side| side.boundary(n).into_iter().map(move |cell| (cell, side)))
        .filter(|&(cell, side)| cell != side.midpoint(n))
        .find(|&(cell, side)| {
            let door = side.doorway_index(cell);
            dijkstra(&g, vec![(door, 0)])
                .into_keys()
                .any(|d| d != door && is_outer(d))
        })
}

/// For a room X, let X^0 be its mundane expansion and X^k be k recursive expansions followed by a
/// mundane expansion. Define
///         shape(X^k) = { {S, T} : some route in X^k joins side S to side T }.
/// The first requirement is:
/// 1. Every room is self-referential: shape(X^1) ⊆ shape(X^0). Note this implies there is some level
///    M(X_1, ..., X_N) with shape(X_i^M) = shape(X_i^(M+1)) and from that point onwards the shape is constant.
///
/// We say X^k has no off-center paths if every route through X^k enters and exits through midpoints
/// of its sides. The second requirement is:
/// 2. For every room X and every k = 1, …, M+1, X^k has no off-center paths.
///
/// From here some sort of induction implies the properties we need for recursion, probably.
fn validate(input: &str) -> Result<()> {
    let mut memo = Memo::new(input);
    memo.extend_to(1);

    // 1. Self-referential
    for &name in memo.rooms.keys() {
        for a in Side::ALL {
            for b in Side::ALL {
                ensure!(
                    !memo.connects(name, 1, a, b) || memo.connects(name, 0, a, b),
                    "{name}: {a:?}-{b:?} connects at recursive level 1 but not in mundane mode"
                );
            }
        }
    }

    // 2. No off-center paths in X^1, …, X^(n+1), where n is the first level every shape settles at.
    // X^(k+1) is built from the level-k shapes, and is checked before its own shapes are used. So every
    // level rests on verified assumptions, shapes only shrink, and the loop ends within 6 levels per room.
    let mut k = 0;
    loop {
        for (&name, room) in &memo.rooms {
            if let Some((cell, side)) = off_center_route(room, &memo.levels[k]) {
                bail!(
                    "{name}: off-center doorway {cell:?} on the {side:?} boundary connects at recursive level {}",
                    k + 1
                );
            }
        }
        memo.extend_to(k + 1);
        if memo.shapes_settled(k) {
            return Ok(());
        }
        k += 1;
    }
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    validate(input).expect("input breaks an assumption the recursion relies on");
    println!("part 1: {}", part1(input, 9));
    eprintln!("({:?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // (input, expected) for part 1
    const EXAMPLES_P1: &[(&str, u64)] = &[(
        indoc! {"
            Room \"T\":

            92tt9
            2929t
            TTt2T
            ttt29
            99t9t

            ##.##
            ##..#
            ..#..
            #...#
            ##.##


            Room \"t\":

            t9tt9
            9t2tt
            t9t9t
            tt22t
            9tt29

            ##.##
            ##..#
            ..#..
            #..##
            ##.##


            Room \"9\":

            92229
            ttt9t
            t2ttt
            t9t29
            9tt9t

            ##.##
            ###.#
            ..#..
            #.###
            ##.##


            Room \"2\":

            92299
            222t2
            222t2
            9t222
            29229

            ##.##
            #..##
            ..#..
            ##..#
            ##.##
        "},
        19472200,
    )];

    #[test]
    fn validate_examples() {
        for &(input, _) in EXAMPLES_P1 {
            validate(input).unwrap();
        }
    }

    #[test]
    fn validate_flags_off_center_route() {
        let (input, _) = EXAMPLES_P1[0];
        // A top row of T rooms gives T's recursive grid a left-to-right route along its top edge
        let input = input.replacen("92tt9", "TTTTT", 1);
        let err = validate(&input).unwrap_err();
        assert!(err.to_string().contains("off-center"), "{err}");
    }

    #[test]
    fn p1() {
        for &(input, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input, 9), expected, "input: {input:?}");
        }
    }

    #[test]
    fn level_one() {
        let (input, _) = EXAMPLES_P1[0];
        assert_eq!(part1(input, 1), 40);
    }
}
