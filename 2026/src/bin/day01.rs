use std::collections::HashMap;

const DAY: u8 = 1;

/// (id, count) pairs, most common first; ties broken by ID.
fn ranked(input: &str) -> Vec<(i64, usize)> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for id in aoc2026::ints(input) {
        *counts.entry(id).or_default() += 1;
    }
    let mut by_count: Vec<(i64, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    by_count
}

fn part1(input: &str) -> i64 {
    ranked(input).iter().take(3).map(|&(id, _)| id).product()
}

fn part2(input: &str) -> i64 {
    ranked(input).iter().rev().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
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
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
