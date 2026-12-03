//! Shared helpers for Advent of Code 2026.

use std::time::Instant;

/// Read `inputs/dayNN.txt` for the given day.
pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("couldn't read {path}: {e} (try `mise run fetch {day}`)"))
}

/// Run a part, printing its answer and how long it took.
pub fn run<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{name}: {answer}  ({:.2?})", start.elapsed());
}

/// Every integer (including negatives) found in a string.
pub fn ints(s: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else {
            if let Ok(n) = cur.parse() {
                out.push(n);
            }
            cur.clear();
            if c == '-' {
                cur.push(c);
            }
        }
    }
    out
}

/// Parse a block of text into a grid of bytes.
pub fn grid(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.as_bytes().to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_parses_signed_numbers() {
        assert_eq!(ints("x=12, y=-3 to 4-5"), vec![12, -3, 4, -5]);
    }
}
