use std::collections::HashSet;

mod microwave {
    use std::str::FromStr;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Button {
        Append(u64),
        Mul(u64),
        Div(u64),
        Replace(u64, u64),
        Oct,
        Bksp,
    }

    impl FromStr for Button {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            fn num(s: &str) -> Result<u64, String> {
                s.parse().map_err(|e| format!("bad number {s:?}: {e}"))
            }

            let s = s.trim_matches(['[', ']']);
            match s {
                "oct" => Ok(Self::Oct),
                "bksp" => Ok(Self::Bksp),
                _ => {
                    if let Some(a) = s.strip_prefix('*') {
                        Ok(Self::Mul(num(a)?))
                    } else if let Some(a) = s.strip_prefix('/') {
                        Ok(Self::Div(num(a)?))
                    } else if let Some((from, to)) = s.split_once("->") {
                        let (from, to) = (num(from)?, num(to)?);
                        if from > 9 || to > 9 {
                            return Err(format!("replace takes single digits: {s:?}"));
                        }
                        Ok(Self::Replace(from, to))
                    } else {
                        Ok(Self::Append(num(s)?))
                    }
                }
            }
        }
    }

    impl Button {
        pub fn apply(self, state: u64) -> u64 {
            match self {
                Self::Append(digit) => 10 * state + digit,
                Self::Mul(a) => state * a,
                Self::Div(a) => state / a,
                Self::Replace(from, to) => replace_digit(state, from, to),
                Self::Oct => to_octal(state),
                Self::Bksp => state / 10,
            }
        }
    }

    fn replace_digit(state: u64, from: u64, to: u64) -> u64 {
        state
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse()
            .unwrap()
    }

    fn to_octal(mut state: u64) -> u64 {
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

    pub fn parse(input: &str) -> Vec<Button> {
        input
            .split_whitespace()
            .map(|s| s.parse().expect("invalid button"))
            .collect()
    }

    /// Press every button in order, starting from `state`.
    #[allow(dead_code)] // only exercised by tests
    pub fn run(state: u64, buttons: &[Button]) -> u64 {
        buttons
            .iter()
            .fold(state, |state, button| button.apply(state))
    }
}

fn part1(input: &str) -> u64 {
    let buttons = microwave::parse(input);
    let mut reachable = HashSet::new();
    let mut frontier = HashSet::from([0]);

    for _ in 0..3 {
        reachable.extend(&frontier);

        let mut next_frontier = HashSet::new();
        for &state in &frontier {
            for &button in &buttons {
                let next = button.apply(state);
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
    let buttons = microwave::parse(input);
    let mut reachable = HashSet::new();
    let mut frontier = HashSet::from([0]);

    loop {
        reachable.extend(&frontier);

        let mut next_frontier = HashSet::new();
        for &state in &frontier {
            for &button in &buttons {
                let next = button.apply(state);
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
    use super::microwave::{self, Button};
    use super::*;

    // (button presses, resulting display value) for microwave::run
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
            let buttons: Vec<Button> = input
                .split(['[', ']'])
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(microwave::run(0, &buttons), expected, "input: {input:?}");
        }
    }

    #[test]
    fn parse_button() {
        assert_eq!("[*9]".parse(), Ok(Button::Mul(9)));
        assert_eq!("[1->8]".parse(), Ok(Button::Replace(1, 8)));
        assert_eq!("[oct]".parse(), Ok(Button::Oct));
        assert!("[bskp]".parse::<Button>().is_err());
        assert!("[10->1]".parse::<Button>().is_err());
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
