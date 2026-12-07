use anyhow::{Context, Result, bail};
use nalgebra::DMatrix;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Location<'a> {
    At(i32, i32),
    From(&'a str, i32, i32),
    Between(&'a str, &'a str),
}

fn tokenize<'a>(s: &'a str) -> Result<Location<'a>> {
    let tokens: Vec<&str> = s.split_whitespace().collect();

    fn parse_pair(s: &str) -> Result<(i32, i32)> {
        let (x, y) = s.split_once(',').context("expected x,y")?;
        Ok((x.parse()?, y.parse()?))
    }
    match tokens.as_slice() {
        [_, "is", "at", p] => {
            let (x, y) = parse_pair(p)?;
            Ok(Location::At(x, y))
        }
        [_, "is", d, "from", a] => {
            let (dx, dy) = parse_pair(d)?;
            Ok(Location::From(a, dx, dy))
        }
        [_, "is", "between", a, "and", b] => Ok(Location::Between(a, b)),
        _ => bail!("Failed to parse {tokens:?}"),
    }
}

fn parse<'a>(input: &'a str) -> Result<Vec<(&'a str, Location<'a>)>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let name = line.split_whitespace().next().context("empty line")?;
            Ok((name, tokenize(line)?))
        })
        .collect()
}

/// Resolves `node` to coordinates if possible
fn compute_loc<'a>(tree: &mut HashMap<&'a str, Location<'a>>, node: &'a str) -> Option<(i32, i32)> {
    let loc = *tree.get(node)?;
    match loc {
        Location::At(x, y) => Some((x, y)),
        Location::From(a, x, y) => {
            let aloc = compute_loc(tree, a)?;
            let nloc = (aloc.0 + x, aloc.1 + y);
            tree.insert(node, Location::At(nloc.0, nloc.1));
            Some(nloc)
        }
        Location::Between(a, b) => {
            let aloc = compute_loc(tree, a)?;
            let bloc = compute_loc(tree, b)?;
            let nloc = ((aloc.0 + bloc.0) / 2, (aloc.1 + bloc.1) / 2);
            tree.insert(node, Location::At(nloc.0, nloc.1));
            Some(nloc)
        }
    }
}

fn part1(input: &str) -> (i32, i32) {
    let mut tree = parse(input).unwrap().into_iter().collect();
    compute_loc(&mut tree, "SHOVEL").expect("SHOVEL is unresolvable")
}

/// Treats every line as a linear equation in the node coordinates and returns the nodes
/// whose position is uniquely determined. x and y never mix, so there is one coefficient
/// matrix with two right-hand sides:
///   at:      x_N = cx
///   from:    x_N - x_A = dx
///   between: 2 x_N - x_A - x_B = 0
/// The system is underdetermined (more unknowns than equations), so we find the nullspace
/// from the SVD: a variable is determined iff it is zero in every nullspace vector.
fn solve_linear<'a>(constraints: &[(&'a str, Location<'a>)]) -> HashMap<&'a str, (i32, i32)> {
    let mut index: HashMap<&'a str, usize> = HashMap::new();
    for &(name, loc) in constraints {
        let mut add = |n: &'a str| {
            let next = index.len();
            index.entry(n).or_insert(next);
        };
        add(name);
        match loc {
            Location::At(..) => {}
            Location::From(a, ..) => add(a),
            Location::Between(a, b) => {
                add(a);
                add(b);
            }
        }
    }

    // Pad to a square matrix so the SVD returns the full V (and thus the whole nullspace).
    let n = index.len();
    let dim = n.max(constraints.len());
    let mut a = DMatrix::<f64>::zeros(dim, dim);
    let mut b = DMatrix::<f64>::zeros(dim, 2);
    for (row, &(name, loc)) in constraints.iter().enumerate() {
        a[(row, index[name])] += 1.0;
        match loc {
            Location::At(x, y) => {
                b[(row, 0)] = x as f64;
                b[(row, 1)] = y as f64;
            }
            Location::From(r, dx, dy) => {
                a[(row, index[r])] -= 1.0;
                b[(row, 0)] = dx as f64;
                b[(row, 1)] = dy as f64;
            }
            Location::Between(p, q) => {
                a[(row, index[name])] += 1.0; // 2 x_N in total
                a[(row, index[p])] -= 1.0;
                a[(row, index[q])] -= 1.0;
            }
        }
    }

    let svd = a.svd(true, true);
    let tol = 1e-8 * svd.singular_values.iter().cloned().fold(0.0, f64::max);
    let v_t = svd.v_t.as_ref().expect("computed v_t");
    let null_rows: Vec<usize> = (0..dim).filter(|&i| svd.singular_values[i] < tol).collect();
    let sol = svd.solve(&b, tol).expect("svd solve");

    let determined: HashMap<&'a str, (i32, i32)> = index
        .iter()
        .filter(|&(_, &i)| null_rows.iter().all(|&r| v_t[(r, i)].abs() < 1e-6))
        .map(|(&name, &i)| {
            (
                name,
                (sol[(i, 0)].round() as i32, sol[(i, 1)].round() as i32),
            )
        })
        .collect();
    eprintln!("{} of {n} nodes uniquely determined", determined.len());
    determined
}

fn part2(input: &str) -> (i32, i32) {
    let known = solve_linear(&parse(input).unwrap());
    known.get("X").copied().expect("X is not uniquely determined")
}

fn main() {
    let input = aoc::input!();
    let t = std::time::Instant::now();
    println!("part 1: {:?}", part1(input));
    println!("part 2: {:?}", part2(input));
    eprintln!("({:?})", t.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    // (input, expected) for each part; the two parts can have different examples
    const EXAMPLES_P1: &[(&str, (i32, i32))] = &[(
        indoc! {"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
        },
        (10185, 13797),
    )];

    #[test]
    fn p1() {
        for &(input, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }
}
