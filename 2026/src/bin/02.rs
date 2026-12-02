use std::iter;

const fn idx(c: char) -> Option<usize> {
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

/// Steps forward around the 6-colour wheel from `from` to `to`; a zero step is a full lap.
fn hop(from: usize, to: usize) -> u64 {
    match (to + 6 - from) % 6 {
        0 => 6,
        d => d as u64,
    }
}

fn part1(input: &str) -> u64 {
    let waypoints: Vec<usize> = iter::once(0)
        .chain(input.trim().chars().map(|c| idx(c).unwrap()))
        .collect();
    waypoints.windows(2).map(|w| hop(w[0], w[1])).sum()
}

fn part2(input: &str) -> u64 {
    let mut counts = [0u64; 6];
    for c in input.trim().chars() {
        counts[idx(c).unwrap()] += 1;
    }

    let mut loc = 0;
    let mut dist = 0;
    while counts.iter().any(|&n| n > 0) {
        let next = (1..=6)
            .rev()
            .map(|step| (loc + step) % 6)
            .find(|&next| counts[next] > 0)
            .unwrap();
        counts[next] -= 1;
        dist += hop(loc, next);
        loc = next;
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
