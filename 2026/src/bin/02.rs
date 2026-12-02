use std::collections::HashMap;
use std::iter;

const fn idx(c: char) -> Option<u64> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn part1(input: &str) -> u64 {
    let waypoints: Vec<u64> = iter::once(0)
        .chain((input).trim().chars().map(|c| idx(c).unwrap()))
        .collect();
    waypoints
        .windows(2)
        .map(|w| match (w[1] + 6 - w[0]) % 6 {
            0 => 6,
            d => d,
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    let mut counts = HashMap::new();
    for idx in "roygbv" // ensure we see all the letters at least once
        .chars()
        .chain(input.trim().chars())
        .map(|c| idx(c).unwrap())
    {
        *counts.entry(idx).or_insert(-1) += 1;
    }

    let mut loc = 0;
    let mut dist = 0;
    while counts.values().any(|&v| v > 0) {
        for i in 0..6 {
            let candidate_next_loc = (loc + 6 - i) % 6;
            if counts[&candidate_next_loc] > 0 {
                *counts.get_mut(&candidate_next_loc).unwrap() -= 1;
                dist += match (candidate_next_loc + 6 - loc) % 6 {
                    0 => 6,
                    d => d,
                };
                loc = candidate_next_loc;
                break;
            }
        }
    }
    dist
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

    // (input, expected) for each part; the two parts can have different examples
    const EXAMPLES_P1: &[(&str, u64)] = &[
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    const EXAMPLES_P2: &[(&str, u64)] = &[
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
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
