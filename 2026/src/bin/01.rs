use std::collections::HashMap;

fn parse_ids(input: &str) -> HashMap<u64, u32> {
    let ids: Vec<u64> = input
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    let mut counts: HashMap<u64, u32> = HashMap::new();

    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn pop_mode(counts: &mut HashMap<u64, u32>) -> u64 {
    let mode = *counts.iter().max_by_key(|&(_, v)| v).unwrap().0;
    counts.remove_entry(&mode);
    mode
}

fn pop_antimode(counts: &mut HashMap<u64, u32>) -> u64 {
    let antimode = *counts.iter().min_by_key(|&(_, v)| v).unwrap().0;
    counts.remove_entry(&antimode);
    antimode
}

fn part1(input: &str) -> u64 {
    let mut counts = parse_ids(input);
    let mut product = 1;
    for _ in 0..3 {
        product *= pop_mode(&mut counts)
    }

    product
}

fn part2(input: &str) -> u64 {
    let mut counts = parse_ids(input);
    let mut product = 1;
    for _ in 0..3 {
        product *= pop_antimode(&mut counts)
    }

    product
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
