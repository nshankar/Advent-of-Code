fn part1(_input: &str) -> u64 {
    todo!()
}

fn part2(_input: &str) -> u64 {
    todo!()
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
    const EXAMPLES_P1: &[(&str, u64)] = &[(
        indoc! {"
            paste
            example
            here
        "},
        0,
    )];

    const EXAMPLES_P2: &[(&str, u64)] = &[(
        indoc! {"
            paste
            example
            here
        "},
        0,
    )];

    #[test]
    fn p1() {
        for &(input, expected) in EXAMPLES_P1 {
            assert_eq!(part1(input), expected, "input: {input:?}");
        }
    }

    #[test]
    #[ignore = "pending part 2"]
    fn p2() {
        for &(input, expected) in EXAMPLES_P2 {
            assert_eq!(part2(input), expected, "input: {input:?}");
        }
    }
}
