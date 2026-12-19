use std::{collections::HashMap, env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "2".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn index(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(from: usize, to: usize) -> usize {
    match (to + 6 - from) % 6 {
        0 => 6,
        d => d,
    }
}

fn part1(input: &str) -> String {
    input
        .trim()
        .chars()
        .fold(('r', 0), |(prev, acc), cur| {
            (cur, acc + distance(index(prev), index(cur)))
        })
        .1
        .to_string()
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part2(input: &str) -> String {
    let mut counter: HashMap<char, usize> = HashMap::new();
    input.trim().chars().for_each(|x| {
        let count = counter.entry(x).or_default();
        *count += 1;
    });

    let mut prev = 'r';
    let mut ans = 6 * counter.get(&'r').copied().unwrap_or(0);
    counter.remove(&'r');

    while !counter.is_empty() {
        let cur = *COLORS
            .iter()
            .filter(|&ch| counter.get(ch).is_some())
            .max_by_key(|&&ch| distance(index(prev), index(ch)))
            .unwrap();

        ans += distance(index(prev), index(cur)) + (counter.get(&cur).unwrap() - 1) * 6;
        counter.remove(&cur);
        prev = cur;
    }
    ans.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_02.rs"));
    }

    #[test]
    fn part1_example() {
        for (index, &(input, expected)) in examples::PART1.iter().enumerate() {
            let actual = part1(input);
            println!("Part 1 example {}: {}", index + 1, actual);
            assert_eq!(actual, expected, "Part 1 example {}", index + 1);
        }
    }

    #[test]
    fn part2_example() {
        for (index, &(input, expected)) in examples::PART2.iter().enumerate() {
            let actual = part2(input);
            println!("Part 2 example {}: {}", index + 1, actual);
            assert_eq!(actual, expected, "Part 2 example {}", index + 1);
        }
    }
}
