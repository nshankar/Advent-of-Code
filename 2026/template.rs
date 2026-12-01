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

    const EXAMPLE: &str = indoc! {"
        paste
        example
        here
    "};

    #[test]
    fn p1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    #[ignore = "pending part 2"]
    fn p2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
