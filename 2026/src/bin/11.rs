use aoc::interval::{Endpoint, Interval};
use aoc::num_or_panic;
use std::collections::BTreeSet;
use std::ops::Bound;
use std::str::FromStr;

/// `Affine function with slope of magnitude 1
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SimpleAffine {
    m: i64,
    b: i64,
}

impl SimpleAffine {
    const IDENTITY: Self = Self::new(1, 0);

    const fn new(m: i64, b: i64) -> Self {
        assert!(m == 1 || m == -1, "slope must be ±1");
        Self { m, b }
    }

    fn is_increasing(self) -> bool {
        self.m == 1
    }

    fn eval(self, x: i64) -> i64 {
        self.m * x + self.b
    }

    /// `self ∘ inner`
    fn compose(self, inner: Self) -> Self {
        Self::new(self.m * inner.m, self.eval(inner.b))
    }

    /// The one input sent to `y`, since a slope of ±1 makes every map invertible
    fn preimage(self, y: i64) -> i64 {
        self.m * (y - self.b)
    }

    fn image_interval(self, interval: Interval<i64>) -> Interval<i64> {
        self.map_bounds(interval, |x| self.eval(x))
    }

    fn preimage_interval(self, interval: Interval<i64>) -> Interval<i64> {
        self.map_bounds(interval, |y| self.preimage(y))
    }

    /// Sends both bounds of `interval` through `g`
    fn map_bounds(self, interval: Interval<i64>, g: impl Fn(i64) -> i64) -> Interval<i64> {
        let lower = interval.lower().bound().map(&g);
        let upper = interval.upper().bound().map(&g);
        if self.is_increasing() {
            Interval::new(lower, upper)
        } else {
            Interval::new(upper, lower)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Piece {
    interval: Interval<i64>,
    f: SimpleAffine,
}

#[derive(Debug, Clone, PartialEq)]
struct SimplePiecewise {
    pieces: Vec<Piece>,
}

impl SimplePiecewise {
    fn identity() -> Self {
        Self {
            pieces: vec![Piece {
                interval: Interval::new(Bound::Unbounded, Bound::Unbounded),
                f: SimpleAffine::IDENTITY,
            }],
        }
    }

    /// `f` on `interval` and the identity everywhere else
    fn on(interval: Interval<i64>, f: SimpleAffine) -> Self {
        let mut out = PiecewiseBuilder::default();
        if let Some(upper) = interval.lower().complement() {
            out.push(
                Interval::new(Bound::Unbounded, upper.bound()),
                SimpleAffine::IDENTITY,
            );
        }
        out.push(interval, f);
        if let Some(lower) = interval.upper().complement() {
            out.push(
                Interval::new(lower.bound(), Bound::Unbounded),
                SimpleAffine::IDENTITY,
            );
        }
        out.finish()
    }

    fn len(&self) -> usize {
        self.pieces.len()
    }

    fn eval(&self, x: i64) -> i64 {
        let point = Endpoint::lower(Bound::Included(x));
        let k = self.pieces.partition_point(|p| p.interval.upper() < point);
        self.pieces[k].f.eval(x)
    }

    fn compose(&self, inner: &Self) -> Self {
        let mut out = PiecewiseBuilder::default();
        for inner_piece in &inner.pieces {
            let image = inner_piece.f.image_interval(inner_piece.interval);
            // The pieces of `self` that overlap the image
            let first = self
                .pieces
                .partition_point(|p| p.interval.upper() < image.lower());
            let end = self
                .pieces
                .partition_point(|p| p.interval.lower() < image.upper());
            let overlapping = self.pieces[first..end].iter();
            let push = |outer_piece: &Piece| {
                let part = image.intersect(outer_piece.interval);
                out.push(
                    inner_piece.f.preimage_interval(part),
                    outer_piece.f.compose(inner_piece.f),
                );
            };
            // A decreasing map reverses order, so walk `self` backwards to keep the result sorted
            if inner_piece.f.is_increasing() {
                overlapping.for_each(push)
            } else {
                overlapping.rev().for_each(push)
            }
        }
        out.finish()
    }

    /// The image of each piece's interval. Each piece maps its interval one to one onto it
    fn images(&self) -> impl Iterator<Item = Interval<i64>> + '_ {
        self.pieces.iter().map(|p| p.f.image_interval(p.interval))
    }

    /// Every input sent into `ys`
    fn preimage(&self, ys: &BTreeSet<i64>) -> BTreeSet<i64> {
        self.pieces
            .iter()
            .zip(self.images())
            .flat_map(|(piece, image)| {
                ys.range((image.lower().bound(), image.upper().bound()))
                    .map(|&y| piece.f.preimage(y))
            })
            .collect()
    }
}

#[derive(Default)]
struct PiecewiseBuilder {
    pieces: Vec<Piece>,
}

impl PiecewiseBuilder {
    fn push(&mut self, interval: Interval<i64>, f: SimpleAffine) {
        if interval.is_empty() {
            return;
        }
        match self.pieces.last_mut() {
            Some(last) => {
                debug_assert_eq!(
                    interval.lower().complement(),
                    Some(last.interval.upper()),
                    "intervals must be pushed in order with no gaps"
                );
                if last.f == f {
                    last.interval =
                        Interval::new(last.interval.lower().bound(), interval.upper().bound());
                    return;
                }
            }
            None => debug_assert_eq!(interval.lower().bound(), Bound::Unbounded),
        }
        self.pieces.push(Piece { interval, f });
    }

    fn finish(self) -> SimplePiecewise {
        debug_assert_eq!(
            self.pieces.last().map(|p| p.interval.upper().bound()),
            Some(Bound::Unbounded),
            "intervals must cover the whole line"
        );
        SimplePiecewise {
            pieces: self.pieces,
        }
    }
}

impl FromStr for SimplePiecewise {
    type Err = anyhow::Error;

    fn from_str(line: &str) -> anyhow::Result<Self> {
        let toks: Vec<&str> = line.split_whitespace().collect();
        let (update, guard) = match toks.iter().position(|&t| t == "if") {
            Some(i) => (&toks[..i], &toks[i + 1..]),
            None => (&toks[..], &toks[toks.len()..]),
        };

        let f = match update {
            ["acc", "=", "acc", "+", b] => SimpleAffine::new(1, num_or_panic(b)),
            ["acc", "=", b, "-", "acc"] => SimpleAffine::new(-1, num_or_panic(b)),
            _ => anyhow::bail!("bad update in {line:?}"),
        };

        let interval = match guard {
            [] => Interval::new(Bound::Unbounded, Bound::Unbounded),
            ["acc", "<", n] => Interval::new(Bound::Unbounded, Bound::Excluded(num_or_panic(n))),
            ["acc", ">", n] => Interval::new(Bound::Excluded(num_or_panic(n)), Bound::Unbounded),
            _ => anyhow::bail!("bad guard in {line:?}"),
        };

        Ok(Self::on(interval, f))
    }
}

fn parse(input: &str) -> Vec<SimplePiecewise> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}

/// Simplify input
fn reduce(program: &[SimplePiecewise]) -> Vec<SimplePiecewise> {
    fn group_for_reduce(program: &[SimplePiecewise]) -> Vec<&[SimplePiecewise]> {
        let mut groups = Vec::new();
        let mut start = 0;
        let mut guards = 0;
        for (i, line) in program.iter().enumerate() {
            if line.len() > 1 {
                if guards == 1 {
                    groups.push(&program[start..i]);
                    start = i;
                    guards = 0;
                }
                guards += 1;
            }
        }
        if start < program.len() {
            groups.push(&program[start..]);
        }
        groups
    }

    group_for_reduce(program)
        .iter()
        .map(|group| {
            group
                .iter()
                .fold(SimplePiecewise::identity(), |acc, line| line.compose(&acc))
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
enum Strategy {
    Forward,
    Backward,
    Midpoint,
    Adaptive,
}

/// Returns |{x in ℤ | program(x)eting  = target}|
/// Solve the (piecewise linear) program both forwards and backwards, meeting in the middle. Either
/// approach on it's own uses too much memory. The forwards direction produces a piecewise linear function f,
/// the backwards directions produces a set of points M, the final answer is |{f⁻¹(m) for m in M}|.
fn bidirectional_solver(program: &[SimplePiecewise], target: i64, strategy: Strategy) -> usize {
    let (mut forward, mut lo) = (SimplePiecewise::identity(), 0);
    let (mut backward, mut hi) = (BTreeSet::from([target]), program.len());
    let started = std::time::Instant::now();
    while lo < hi {
        let step = std::time::Instant::now();
        let advance_forward = match strategy {
            Strategy::Forward => true,
            Strategy::Backward => false,
            Strategy::Midpoint => lo < program.len() / 2,
            Strategy::Adaptive => forward.len() <= backward.len(),
        };
        let direction = if advance_forward {
            forward = program[lo].compose(&forward);
            lo += 1;
            "forward "
        } else {
            hi -= 1;
            backward = program[hi].preimage(&backward);
            "backward"
        };
        eprintln!(
            "{direction} in {:>12?} (total {:>12?}): lines [0, {lo}) forward: {} pieces, lines [{hi}, {}) backward: {} values",
            step.elapsed(),
            started.elapsed(),
            forward.len(),
            program.len(),
            backward.len()
        );
    }

    let step = std::time::Instant::now();
    let values: Vec<i64> = backward.into_iter().collect();
    let rank =
        |end: Endpoint<i64>| values.partition_point(|&y| Endpoint::lower(Bound::Included(y)) < end);
    let count: usize = forward
        .images()
        .map(|image| rank(image.upper()) - rank(image.lower()))
        .sum();
    eprintln!(
        "meet     in {:>12?} (total {:>12?}): {count} starting values",
        step.elapsed(),
        started.elapsed()
    );
    count
}

fn part1(input: &str) -> i64 {
    parse(input).iter().fold(2026, |acc, f| f.eval(acc))
}

fn part2(input: &str) -> u64 {
    let program = parse(input);
    let program = reduce(&program);
    bidirectional_solver(&program, 2026, Strategy::Adaptive) as u64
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

    // (input, expected) for each part; the two parts can have different examples
    const EXAMPLES_P2: &[(&str, u64)] = &[(
        indoc! {"
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359
        "},
        40,
    )];

    #[test]
    fn p2() {
        for &(input, expected) in EXAMPLES_P2 {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }

    #[test]
    fn strategies_agree() {
        for &(input, expected) in EXAMPLES_P2 {
            let program = reduce(&parse(input));
            for strategy in [
                Strategy::Forward,
                Strategy::Backward,
                Strategy::Midpoint,
                Strategy::Adaptive,
            ] {
                let count = bidirectional_solver(&program, 2026, strategy);
                assert_eq!(count as u64, expected, "{strategy:?}");
            }
        }
    }

    /// The `MAX_DEPTH` env var bounds the timing tests below, falling back to `default`
    fn max_depth(default: usize) -> usize {
        std::env::var("MAX_DEPTH")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    }

    #[test]
    #[ignore = "timing harness, bounded by MAX_DEPTH"]
    fn forward_depth() {
        let program = reduce(&parse(aoc::input!()));
        let depth = max_depth(program.len()).min(program.len());
        bidirectional_solver(&program[..depth], 2026, Strategy::Forward);
    }

    #[test]
    #[ignore = "timing harness, bounded by MAX_DEPTH"]
    fn backward_depth() {
        let program = reduce(&parse(aoc::input!()));
        let depth = max_depth(program.len()).min(program.len());
        bidirectional_solver(&program[program.len() - depth..], 2026, Strategy::Backward);
    }
}
