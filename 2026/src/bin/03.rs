use ndarray::Array2;
use std::cmp;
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
    // TODO: clean up
    let lines: Vec<_> = input.split_whitespace().collect();
    let rows = lines.len();
    let cols = lines.first().unwrap().len();

    let mut arr = Array2::default((rows, cols));

    for (i, line) in lines.iter().enumerate() {
        for (j, ch) in line.chars().enumerate() {
            match ch {
                '#' => arr[[i, j]] = true,
                '.' => {}
                c => panic!("Unexpected character: {c}"),
            };
        }
    }

    arr
}

fn count_squares_at(idx: [usize; 2], arr: &Array2<bool>) -> u64 {
    // Count squares in arr assuming idx is the top left for axis aligned squares
    let (rows, cols) = arr.dim();
    let max_side_len = cmp::min(rows - idx[0], cols - idx[1]);
    let mut count = 0;

    for side_len in 1..max_side_len {
        if arr[idx]
            && arr[[idx[0] + side_len, idx[1]]]
            && arr[[idx[0], idx[1] + side_len]]
            && arr[[idx[0] + side_len, idx[1] + side_len]]
        {
            count += 1;
        }
    }
    count
}

fn count_rotated_squares_at(idx: [usize; 2], arr: &Array2<bool>) -> u64 {
    let (rows, cols) = arr.dim();
    let mut count = 0;

    for i in idx[0]..rows {
        for j in idx[1] + 1..cols {
            if arr[[i, j]] {
                count += is_rotated_square(idx, [i, j], arr) as u64;
            }
        }
    }
    count
}

fn is_rotated_square(top: [usize; 2], right: [usize; 2], arr: &Array2<bool>) -> bool {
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
    let (rows, cols) = arr.dim();
    let mut squares = 0;
    for i in 0..rows {
        for j in 0..cols {
            if arr[[i, j]] {
                squares += count_squares_at([i, j], &arr)
            }
        }
    }
    squares
}

fn part2(input: &str) -> u64 {
    let arr = parse(input);
    let (rows, cols) = arr.dim();
    let mut squares = 0;
    for i in 0..rows {
        for j in 0..cols {
            if arr[[i, j]] {
                squares += count_rotated_squares_at([i, j], &arr)
            }
        }
    }
    squares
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
