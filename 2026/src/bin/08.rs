use aoc::num_or_panic;

fn compute_nth_tail(chars: &[char], n: usize) -> Vec<char> {
    chars[n - 1..2 * n - 1].iter().copied().rev().collect()
}

fn password_algorithm(seed: &str, stopping_length: usize) -> Vec<char> {
    let mut n = 1;
    let mut chars: Vec<_> = seed.chars().collect();

    while chars.len() < stopping_length {
        let tail = compute_nth_tail(chars.as_slice(), n);
        chars.extend(tail);
        n += 1;
    }
    chars
}

fn parse(input: &str) -> (&str, usize, usize) {
    let lines: Vec<&str> = input.lines().collect();
    fn extract_val(line: &str) -> &str {
        line.split_once(':').unwrap().1.trim()
    }

    let seed = extract_val(lines[0]);
    let start: usize = num_or_panic(extract_val(lines[1]));
    let length: usize = num_or_panic(extract_val(lines[2]));

    (seed, start, length)
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let password_vec = password_algorithm(seed, start + length);
    password_vec[start - 1..start + length - 1].iter().collect()
}

fn find_password_step(seed_len: usize, start: usize, length: usize) -> Option<usize> {
    // length at step is L(n) = seed.len() + (n * (n-1)) / 2
    // We to choose n such that [L(n)..L(n+1)] covers [start..start + length].
    // In some cases there may not be such an n (for example if length is very long!)
    // so this function can also return None.
    let a = start.checked_sub(seed_len)?;
    #[allow(clippy::manual_div_ceil)]
    let n = (1 + (1 + 8 * a).isqrt()) / 2; // largest n with L(n) <= start
    let l_next = seed_len + n * (n + 1) / 2;
    (start + length <= l_next).then_some(n)
}

fn part2(input: &str) -> String {
    const EXTRA_START: usize = 100000000000000;
    let (seed, preproc_start, length) = parse(input);
    let start = preproc_start + EXTRA_START;

    // The idea here is that we don't need to compute the entire password_vec, we just need to
    // compute enough of it so that the tail which covers [start..start + length] is determined.
    let stopping_length = (start + EXTRA_START).isqrt() * 10; // reasonable overestimate 
    let password_vec = password_algorithm(seed, stopping_length);

    // Now we can directly compute the tail we care about and skip intermediate work/storage
    let n = find_password_step(seed.len(), start, length)
        .expect("Oops the password straddles two tails.");
    let tail = compute_nth_tail(&password_vec, n);
    let tail_start_idx = seed.len() + (n * (n - 1)) / 2;
    let rel_start = start - tail_start_idx - 1;
    tail[rel_start..rel_start + length].iter().collect()
}

fn main() {
    let input = aoc::input!();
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
    const EXAMPLES_P1: &[(&str, &str)] = &[(
        indoc! {"
Seed: abcde
Password start: 60
Password length: 8
        "},
        "dceacbed",
    )];

    const EXAMPLES_P2: &[(&str, &str)] = &[(
        indoc! {"
Seed: abcde
Password start: 60
Password length: 8
        "},
        "edebcaac",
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
