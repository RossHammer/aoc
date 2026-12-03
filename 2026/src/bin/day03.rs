const DAY: u8 = 3;

/// Each row as a bitset (bit `c` set = tree at column `c`), plus the map width.
fn parse(input: &str) -> (Vec<Vec<u64>>, usize) {
    let grid = aoc2026::grid(input.trim());
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    let rows = grid
        .iter()
        .map(|row| {
            let mut bits = vec![0u64; width.div_ceil(64)];
            for (c, &cell) in row.iter().enumerate() {
                if cell == b'#' {
                    bits[c / 64] |= 1 << (c % 64);
                }
            }
            bits
        })
        .collect();
    (rows, width)
}

/// Number of columns `c` where bits `c` and `c + k` are both set.
fn pairs_at_distance(bits: &[u64], k: usize) -> u64 {
    let (word_shift, bit_shift) = (k / 64, k % 64);
    let mut count = 0;
    for i in 0..bits.len() {
        // (bits >> k), word i
        let lo = bits.get(i + word_shift).copied().unwrap_or(0) >> bit_shift;
        let hi = match bit_shift {
            0 => 0,
            s => bits.get(i + word_shift + 1).copied().unwrap_or(0) << (64 - s),
        };
        count += (bits[i] & (lo | hi)).count_ones() as u64;
    }
    count
}

fn part1(input: &str) -> i64 {
    let (rows, width) = parse(input);
    let mut total = 0;
    for r in 0..rows.len() {
        for k in 1..(rows.len() - r).min(width) {
            let both: Vec<u64> = rows[r].iter().zip(&rows[r + k]).map(|(a, b)| a & b).collect();
            total += pairs_at_distance(&both, k);
        }
    }
    total as i64
}

fn part2(input: &str) -> i64 {
    let grid = aoc2026::grid(input.trim());
    let is_tree = |x: i64, y: i64| {
        x >= 0 && y >= 0 && grid.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&b'#')
    };
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == b'#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();

    // Each square is counted from its one side p -> q whose vector (dx, dy) has
    // dx > 0, dy >= 0 and whose other corners lie on the +90 degree side, (-dy, dx).
    let mut count = 0;
    for &(px, py) in &trees {
        for &(qx, qy) in &trees {
            let (dx, dy) = (qx - px, qy - py);
            if dx > 0 && dy >= 0 && is_tree(px - dy, py + dx) && is_tree(qx - dy, qy + dx) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let input = aoc2026::input(DAY);
    aoc2026::run("Part 1", || part1(&input));
    aoc2026::run("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: &[(&str, i64)] = &[
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#..#\n.....\n.....\n.#..#\n.....", 1),
        (".....\n.....\n.##..\n.##..\n.....", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
        ("#..#\n.##.\n.##.\n#..#", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
        ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
        (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
        ("#####\n#####\n#####\n#####\n#####", 30),
    ];

    /// Check every top-left corner and every size directly.
    fn brute_force(input: &str) -> i64 {
        let g = aoc2026::grid(input.trim());
        let tree = |r: usize, c: usize| g.get(r).and_then(|row| row.get(c)) == Some(&b'#');
        let mut n = 0;
        for r in 0..g.len() {
            for c in 0..g[r].len() {
                for k in 1..g.len().max(g[r].len()) {
                    if tree(r, c) && tree(r, c + k) && tree(r + k, c) && tree(r + k, c + k) {
                        n += 1;
                    }
                }
            }
        }
        n
    }

    #[test]
    fn part1_examples() {
        for &(map, expected) in EXAMPLES {
            assert_eq!(part1(map), expected, "map:\n{map}");
            assert_eq!(brute_force(map), expected, "brute force, map:\n{map}");
        }
    }

    #[test]
    fn part1_matches_brute_force_on_wide_map() {
        // Wider than 64 columns so square edges cross bitset word boundaries.
        // Uses the real puzzle input when present (inputs/ is gitignored).
        let path = format!("{}/inputs/day03.txt", env!("CARGO_MANIFEST_DIR"));
        let Ok(input) = std::fs::read_to_string(path) else { return };
        assert_eq!(part1(&input), brute_force(&input));
    }

    #[test]
    fn part2_examples() {
        let examples: &[(&str, i64)] = &[
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
        ];
        for &(map, expected) in examples {
            assert_eq!(part2(map), expected, "map:\n{map}");
        }
    }
}
