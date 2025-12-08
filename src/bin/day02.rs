use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    let path = Path::new("inputs/day02_demo.txt");
    match solve_part1(path) {
        Ok(sum) => println!("The sum of invalid IDs is: {}", sum),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn parse_range(s: String) -> Option<(u64, u64)> {
    let mut parts = s.trim().split('-');
    let start = parts.next()?.parse().ok()?;
    let end = parts.next()?.parse().ok()?;
    Some((start, end))
}

fn is_invalid(id: u64) -> bool {
    let s = id.to_string();
    let len = s.len();
    if len < 2 || !len.is_multiple_of(2) {
        return false;
    }
    let mid = len / 2;
    let (first, second) = s.split_at(mid);
    first == second
}

fn solve_part1(path: &Path) -> io::Result<u64> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let sum_of_invalid_ids: u64 = reader
        .split(b',')
        .filter_map(|tuple| tuple.ok())
        .filter_map(|s| parse_range(String::from_utf8(s).expect("invalid utf-8")))
        .flat_map(|(start, end)| start..=end)
        .filter(|&id| is_invalid(id))
        .sum();
    Ok(sum_of_invalid_ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_part1() {
        let path = Path::new("inputs/day02_demo.txt");
        let res = solve_part1(path).unwrap();
        assert_eq!(res, 1227775554);
    }

    #[test]
    fn test_input_part1() {
        let path = Path::new("inputs/day02.txt");
        let res = solve_part1(path).unwrap();
        assert_eq!(res, 18952700150);
    }
}
