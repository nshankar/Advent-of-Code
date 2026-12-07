use aoc::num_or_panic;
use ndarray::{Array2, ArrayView2, s};
use std::collections::{HashMap, HashSet};

fn parse(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in input.split_whitespace() {
        let (node, nbrs) = line.split_once('-').unwrap();
        let node = num_or_panic::<u64>(node);
        for nbr in nbrs.split(',') {
            let nbr = num_or_panic::<u64>(nbr);
            graph.entry(node).or_default().insert(nbr);
            graph.entry(nbr).or_default().insert(node);
        }
    }
    graph
}

fn compute_unoriented_grid(graph: HashMap<u64, HashSet<u64>>) -> Array2<u64> {
    // Seed the grid
    let n = graph.len().isqrt();
    let mut grid = Array2::<u64>::zeros((n, n));
    let (&corner, corner_nbrs) = graph
        .iter()
        .find(|(_, nbrs)| nbrs.len() == 2)
        .expect("No corner node found.");
    let mut used = HashSet::from([corner]);
    grid[[0, 0]] = corner;
    for (slot, &nbr) in [[1, 0], [0, 1]].into_iter().zip(corner_nbrs) {
        grid[slot] = nbr;
        used.insert(nbr);
    }

    // Grid now has a unique solution and we can fill it in
    for s in 2..=2 * (n - 1) {
        // Fill cells on the anti-diagonal i + j = s, interior cells before border cells.
        let mut cells: Vec<(usize, usize)> = (s.saturating_sub(n - 1)..=s.min(n - 1))
            .map(|i| (i, s - i))
            .collect();
        cells.sort_by_key(|&(i, j)| i == 0 || j == 0);

        for (i, j) in cells {
            let up = (i > 0).then(|| &graph[&grid[[i - 1, j]]]);
            let left = (j > 0).then(|| &graph[&grid[[i, j - 1]]]);
            let candidates: Vec<u64> = match (up, left) {
                (Some(a), Some(b)) => a.intersection(b).copied().collect(),
                (Some(a), None) | (None, Some(a)) => a.iter().copied().collect(),
                (None, None) => unreachable!(),
            };
            let mut unused = candidates.into_iter().filter(|v| !used.contains(v));
            let v = unused.next().expect("no unused candidate");
            assert!(unused.next().is_none(), "ambiguous candidate at ({i}, {j})");
            grid[[i, j]] = v;
            used.insert(v);
        }
    }
    grid
}

fn orientations(grid: ArrayView2<u64>) -> Vec<ArrayView2<u64>> {
    let mut out = Vec::with_capacity(8);
    for base in [grid, grid.reversed_axes()] {
        out.push(base.slice_move(s![.., ..]));
        out.push(base.slice_move(s![..;-1, ..]));
        out.push(base.slice_move(s![..,    ..;-1]));
        out.push(base.slice_move(s![..;-1, ..;-1]));
    }
    out
}

fn part1(input: &str) -> u64 {
    let graph = parse(input);
    let n = graph.len().isqrt();
    assert!(n % 2 == 1); // otherwise "middle of grid" is poorly defined
    let grid = compute_unoriented_grid(graph);
    grid[[n / 2, n / 2]]
}

/// Helper that returns the translation (known - observed) if `observed` and `known`
/// have the same labels and are translations of each other, else `None`.
fn translation(
    observed: &HashMap<u64, (usize, usize)>,
    known: &HashMap<u64, (usize, usize)>,
) -> Option<(isize, isize)> {
    if observed.len() != known.len() || !known.keys().all(|k| observed.contains_key(k)) {
        return None;
    }
    let mut deltas = known.iter().map(|(label, &(ki, kj))| {
        let (oi, oj) = observed[label];
        (ki as isize - oi as isize, kj as isize - oj as isize)
    });
    let first = deltas.next()?;
    deltas.all(|d| d == first).then_some(first)
}

fn part2(input: &str) -> (usize, usize) {
    let graph = parse(input);
    let known_indices: HashMap<u64, (usize, usize)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let n = graph.len().isqrt();
    assert!(n % 2 == 1); // otherwise "middle of grid" is poorly defined
    let unoriented_grid = compute_unoriented_grid(graph);
    for grid in orientations(unoriented_grid.view()) {
        let observed_indices: HashMap<u64, (usize, usize)> = grid
            .indexed_iter()
            .filter(|&(_, val)| [1, 2, 3].contains(val))
            .map(|(idx, &val)| (val, idx))
            .collect();

        if let Some((di, dj)) = translation(&observed_indices, &known_indices) {
            let ((i, j), _) = grid
                .indexed_iter()
                .find(|&(_, &val)| val == 2026)
                .expect("2026 not in grid");
            return ((i as isize + di) as usize, (j as isize + dj) as usize);
        }
    }

    panic!("no orientation matches the known indices")
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    println!("part 1: {}", part1(input));
    println!("part 2: {:?}", part2(input));
    eprintln!("({:?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // (input, expected) for each part; the two parts can have different examples
    const EXAMPLES_P1: &[(&str, u64)] = &[(
        indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "},
        6,
    )];

    #[test]
    fn p1() {
        for &(input, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }
}
