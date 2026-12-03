use ndarray::{Array2, ArrayView2};
use std::ops::{Add, Sub};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Point {
    r: isize,
    c: isize,
}

impl Point {
    fn new(idx: [usize; 2]) -> Self {
        Self {
            r: idx[0] as isize,
            c: idx[1] as isize,
        }
    }

    fn perp(self) -> Self {
        Self {
            r: self.c,
            c: -self.r,
        }
    }

    // Converts to [usize; 2] if both coordinates are >= 0
    fn as_idx(self) -> Option<[usize; 2]> {
        let r = usize::try_from(self.r).ok()?;
        let c = usize::try_from(self.c).ok()?;
        Some([r, c])
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            r: self.r - rhs.r,
            c: self.c - rhs.c,
        }
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            r: self.r + rhs.r,
            c: self.c + rhs.c,
        }
    }
}

fn parse(input: &str) -> Array2<bool> {
    let mut rows = 0;
    let mut cells = Vec::new();
    for line in input.split_whitespace() {
        rows += 1;
        cells.extend(line.chars().map(|c| match c {
            '#' => true,
            '.' => false,
            c => panic!("Unexpected character: {c}"),
        }));
    }
    let cols = cells.len() / rows;
    Array2::from_shape_vec((rows, cols), cells).unwrap()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SquareKind {
    AxisAligned,
    Any,
}

fn count_squares_at(idx: [usize; 2], arr: ArrayView2<bool>, kind: SquareKind) -> u64 {
    // Count squares whose top-left corner is idx; `right` is the top-right corner
    let (rows, cols) = arr.dim();
    let mut count = 0;

    for i in idx[0]..rows {
        if kind == SquareKind::AxisAligned && i != idx[0] {
            continue;
        }
        for j in idx[1] + 1..cols {
            if arr[[i, j]] {
                count += is_rotated_square(idx, [i, j], arr) as u64;
            }
        }
    }
    count
}

fn is_rotated_square(top: [usize; 2], right: [usize; 2], arr: ArrayView2<bool>) -> bool {
    let top = Point::new(top);
    let right = Point::new(right);
    let left = top + (right - top).perp();
    let bottom = left + (right - top);

    [top, right, left, bottom]
        .into_iter()
        .all(|p| p.as_idx().and_then(|idx| arr.get(idx)) == Some(&true))
}

fn part1(input: &str) -> u64 {
    let arr = parse(input);
    let view = arr.view();
    view.indexed_iter()
        .filter(|&(_, &v)| v)
        .map(|((i, j), _)| count_squares_at([i, j], view, SquareKind::AxisAligned))
        .sum()
}

fn part2(input: &str) -> u64 {
    let arr = parse(input);
    let view = arr.view();
    view.indexed_iter()
        .filter(|&(_, &v)| v)
        .map(|((i, j), _)| count_squares_at([i, j], view, SquareKind::Any))
        .sum()
}

fn main() {
    let input = aoc2026::input!();
    let t = std::time::Instant::now();
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
    eprintln!("({:?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // (input, expected) for each part; the two parts can have different examples
    const EXAMPLES_P1: &[(&str, u64)] = &[
        (
            indoc! {"
#...#
.....
.....
.....
#...#
        "},
            1,
        ),
        (
            indoc! {"
.#..#
.....
.....
.#..#
.....
        "},
            1,
        ),
        (
            indoc! {"
.....
.....
.##..
.##..
.....
        "},
            1,
        ),
        (
            indoc! {"
#.###
.##.#
##.##
.#.#.
.##.#
        "},
            1,
        ),
        (
            indoc! {"
#..#
.##.
.##.
#..#
        "},
            2,
        ),
        (
            indoc! {"
#...#
.....
..#.#
.....
#.#.#
        "},
            2,
        ),
        (
            indoc! {"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
        "},
            2,
        ),
        (
            indoc! {"
.##..
.##.#
.....
#.##.
..##.
        "},
            2,
        ),
        (
            indoc! {"
#.#.#
.....
#.#.#
.....
#.#.#
        "},
            5,
        ),
        (
            indoc! {"
#####
#####
#####
#####
#####
        "},
            30,
        ),
    ];

    const EXAMPLES_P2: &[(&str, u64)] = &[
        (
            indoc! {"
#...#
.....
.....
.....
#...#
        "},
            1,
        ),
        (
            indoc! {"
.#...
....#
.....
#....
...#.
        "},
            1,
        ),
        (
            indoc! {"
..#..
.....
#...#
.....
..#..
        "},
            1,
        ),
        (
            indoc! {"
....#..
.......
#......
.......
......#
.......
..#....
        "},
            1,
        ),
        (
            indoc! {"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
        "},
            6,
        ),
        (
            indoc! {"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
        "},
            6,
        ),
        (
            indoc! {"
#.###
.##.#
##.##
.#.#.
.##.#
        "},
            5,
        ),
        (
            indoc! {"
#######
#######
#######
#######
#######
#######
#######
        "},
            196,
        ),
    ];

    #[test]
    fn p1() {
        for &(input, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn p2() {
        for &(input, expected) in EXAMPLES_P2 {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }
}
