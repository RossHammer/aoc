const DAY: u8 = 2;

const COLORS: &[u8; 6] = b"roygbv";

fn color(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&x| x == c)
        .unwrap_or_else(|| panic!("unexpected waypoint color {:?}", c as char))
}

/// Distance from waypoint color `pos` to the *next* waypoint of color `target`
/// (never 0: the same color is a full lap of 6 away).
fn dist(pos: usize, target: usize) -> usize {
    match (target + 6 - pos) % 6 {
        0 => 6,
        d => d,
    }
}

fn part1(input: &str) -> i64 {
    let mut pos = 0; // start on red
    let mut total = 0;
    for c in input.trim().bytes() {
        let target = color(c);
        total += dist(pos, target) as i64;
        pos = target;
    }
    total
}

fn part2(input: &str) -> i64 {
    let mut counts = [0usize; 6];
    for c in input.trim().bytes() {
        counts[color(c)] += 1;
    }
    let mut pos = 0; // start on red
    let mut total = 0;
    // Greedy: same color (6) first, then the color just behind us (5), and so on.
    while let Some(target) = (0..6).map(|k| (pos + 6 - k) % 6).find(|&t| counts[t] > 0) {
        total += dist(pos, target) as i64;
        counts[target] -= 1;
        pos = target;
    }
    total
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
