use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::str::FromStr;

const STARTING_POSITION: i16 = 50;
const MODULO: i16 = 100;

fn main() {
    let path = Path::new("inputs/day01.txt");
    match solve_part2(path) {
        Ok(combination) => println!("{combination}"),
        Err(e) => eprintln!("Error: {e}"),
    }
}

enum Direction {
    Left,
    Right,
}

impl Direction {
    fn apply(&self, curr: i16, amount: i16) -> i16 {
        match self {
            Direction::Left => (curr - amount).rem_euclid(MODULO),
            Direction::Right => (curr + amount).rem_euclid(MODULO),
        }
    }
}

fn parse_line(line: &str) -> Option<(Direction, i16)> {
    let (raw_dir, raw_num) = line.split_at(1);
    let dir = match raw_dir.chars().next()? {
        'L' => Direction::Left,
        'R' => Direction::Right,
        _ => return None,
    };
    let num = i16::from_str(raw_num).ok()?;
    Some((dir, num))
}

#[allow(dead_code)]
fn solve_part1(path: &Path) -> io::Result<i16> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let count = reader
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| parse_line(&line))
        .scan(STARTING_POSITION, |curr, (dir, num)| {
            *curr = dir.apply(*curr, num);
            Some(*curr)
        })
        .filter(|&pos| pos == 0)
        .count() as i16;

    Ok(count)
}

fn count_zeros_in_move(curr: i16, dir: &Direction, amount: i16) -> i32 {
    let count = match dir {
        Direction::Left => {
            let val = amount as i32 - curr as i32;
            let floor_max_m = val.div_euclid(MODULO as i32);
            let ceil_min_m = if curr == 0 { 1 } else { 0 };
            floor_max_m - ceil_min_m + 1
        }
        Direction::Right => {
            let floor_max_m = (amount as i32 + curr as i32) / MODULO as i32;
            let ceil_min_m = (curr as i32 + MODULO as i32) / MODULO as i32;
            floor_max_m - ceil_min_m + 1
        }
    };
    count.max(0)
}

fn solve_part2(path: &Path) -> io::Result<i32> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let count = reader
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| parse_line(&line))
        .scan(STARTING_POSITION, |curr, (dir, amount)| {
            let zeros_in_move = count_zeros_in_move(*curr, &dir, amount);
            *curr = dir.apply(*curr, amount);
            Some(zeros_in_move)
        })
        .sum::<i32>();

    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demo_part1() {
        let path = Path::new("inputs/day01_demo.txt");
        let res = solve_part1(path).unwrap();
        assert_eq!(res, 3);
    }

    #[test]
    fn test_input_part1() {
        let path = Path::new("inputs/day01.txt");
        let res = solve_part1(path).unwrap();
        assert_eq!(res, 1007);
    }

    #[test]
    fn test_demo_part2() {
        let path = Path::new("inputs/day01_demo.txt");
        let res = solve_part2(path).unwrap();
        assert_eq!(res, 6);
    }

    #[test]
    fn test_input_part2() {
        let path = Path::new("inputs/day01.txt");
        let res = solve_part2(path).unwrap();
        assert_eq!(res, 5820);
    }
}
