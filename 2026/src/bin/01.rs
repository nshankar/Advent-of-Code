use std::collections::HashMap;

fn parse_ids(input: &str) -> Vec<(u64, u32)> {
    let mut counts = HashMap::new();
    for id in input.split_whitespace().map(|n| n.parse().unwrap()) {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by_key(|&(_, c)| c);
    v
}

fn part1(input: &str) -> u64 {
    let counts = parse_ids(input);
    counts[counts.len() - 3..]
        .iter()
        .map(|&(id, _)| id)
        .product()
}

fn part2(input: &str) -> u64 {
    let counts = parse_ids(input);
    counts[0..3].iter().map(|&(id, _)| id).product()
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

    const EXAMPLE: &str = indoc! {"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
    "};

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
