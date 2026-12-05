use std::collections::HashSet;

struct Microwave;

impl Microwave {
    fn append(state: u64, digit: u64) -> u64 {
        10 * state + digit
    }

    fn replace(state: u64, from: u64, to: u64) -> u64 {
        assert!(from <= 9 && to <= 9);
        state
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap()
    }

    fn oct(mut state: u64) -> u64 {
        let mut oct_digits = Vec::new();
        while state > 0 {
            oct_digits.push((state % 8) as u8);
            state /= 8;
        }

        oct_digits
            .iter()
            .rev()
            .fold(0, |acc, &d| acc * 10 + d as u64)
    }

    fn run(state: u64, input: Vec<&str>) -> u64 {
        fn num(s: &str) -> u64 {
            s.parse().unwrap()
        }

        input.into_iter().fold(state, |state, button| {
            let button = button.trim_matches(['[', ']']);
            match button {
                "oct" => Self::oct(state),
                "bksp" => state / 10,
                _ if button.starts_with('*') => state * num(&button[1..]),
                _ if button.starts_with('/') => state / num(&button[1..]),
                _ => match button.split_once("->") {
                    Some((from, to)) => Self::replace(state, num(from), num(to)),
                    None => Self::append(state, num(button)),
                },
            }
        })
    }
}

fn part1(input: &str) -> u64 {
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut reachable = HashSet::new();
    let mut frontier = HashSet::from([0]);

    for _ in 0..3 {
        reachable.extend(&frontier);

        let mut next_frontier = HashSet::new();
        for &state in &frontier {
            for &button in &buttons {
                let next = Microwave::run(state, vec![button]);
                if !reachable.contains(&next) {
                    next_frontier.insert(next);
                }
            }
        }
        frontier = next_frontier;
    }
    reachable.extend(&frontier);
    reachable.iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut reachable = HashSet::new();
    let mut frontier = HashSet::from([0]);

    loop {
        reachable.extend(&frontier);

        let mut next_frontier = HashSet::new();
        for &state in &frontier {
            for &button in &buttons {
                let next = Microwave::run(state, vec![button]);
                if !reachable.contains(&next) && next <= 9999 {
                    next_frontier.insert(next);
                }
            }
        }
        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }
    reachable.extend(&frontier);
    reachable.iter().sum()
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

    // (button presses, resulting display value) for Microwave::run
    const MICROWAVE_EXAMPLES: &[(&str, u64)] = &[
        ("", 0),
        ("[9][oct][bksp]", 1),
        ("[9][/2][/2]", 2),
        ("[9][/2]", 4),
        ("[9][oct][/2]", 5),
        ("[9][*9][bksp]", 8),
        ("[9]", 9),
        ("[9][oct]", 11),
        ("[9][oct][oct]", 13),
        ("[9][/2][*9]", 36),
        ("[9][*9][/2]", 40),
        ("[9][9][/2]", 49),
        ("[9][*9]", 81),
        ("[9][*9][1->9]", 89),
        ("[9][9]", 99),
        ("[9][oct][9]", 119),
        ("[9][*9][oct]", 121),
        ("[9][9][oct]", 143),
        ("[9][*9][*9]", 729),
        ("[9][*9][9]", 819),
        ("[9][9][*9]", 891),
        ("[9][9][9]", 999),
    ];

    const EXAMPLES_P1: &[(&str, u64)] = &[("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)];

    const EXAMPLES_P2: &[(&str, u64)] = &[("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)];

    #[test]
    fn execute() {
        for &(input, expected) in MICROWAVE_EXAMPLES {
            let buttons = input.split(['[', ']']).filter(|s| !s.is_empty()).collect();
            assert_eq!(Microwave::run(0, buttons), expected, "input: {input:?}");
        }
    }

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
