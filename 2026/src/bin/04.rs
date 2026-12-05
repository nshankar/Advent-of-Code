fn instructions(barcode: &[char], n: usize) -> Option<Vec<char>> {
    let mut pattern: Vec<char> = vec!['?'; n];
    for chunk in barcode.chunks(n) {
        for (i, &c) in chunk.iter().enumerate() {
            match (pattern[i], c) {
                (_, '?') => {}
                ('?', new) => pattern[i] = new,
                (old, new) if old == new => {}
                _ => return None,
            }
        }
    }
    Some(pattern)
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .split_whitespace()
        .map(|s| s.chars().collect())
        .collect()
}

fn smallest_pattern_len(barcode: &[char]) -> usize {
    (1..=barcode.len())
        .find(|&n| instructions(barcode, n).is_some())
        .expect("n = barcode.len() always works")
}

fn part1(input: &str) -> u64 {
    parse(input)
        .iter()
        .map(|barcode| smallest_pattern_len(barcode))
        .sum::<usize>() as u64
}

fn part2(input: &str) -> u64 {
    let barcode: Vec<char> = parse(input).into_iter().flatten().collect();
    smallest_pattern_len(&barcode) as u64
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
    const EXAMPLES_P1: &[(&str, u64)] = &[
        (
            indoc! {"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
        "},
            16,
        ),
        (
            indoc! {"
rgbrgbrgbr
        "},
            3,
        ),
        (
            indoc! {"
?rv
        "},
            2,
        ),
        (
            indoc! {"
o??v???y
        "},
            5,
        ),
        (
            indoc! {"
??bg?v??
        "},
            4,
        ),
        (
            indoc! {"
??b?????
        "},
            1,
        ),
        (
            indoc! {"
???
        "},
            1,
        ),
    ];

    const EXAMPLES_P2: &[(&str, u64)] = &[(
        indoc! {"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
        "},
        16,
    )];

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
