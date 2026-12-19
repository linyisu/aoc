use std::{collections::HashMap, env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "1".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let nums: Vec<u32> = input.lines().map(|x| x.parse::<u32>().unwrap()).collect();

    let mut count: HashMap<u32, u32> = HashMap::new();
    for num in nums {
        let value = count.entry(num).or_default();
        *value += 1;
    }

    let mut count: Vec<_> = count.iter().collect();
    count.sort_by(|a, b| b.1.cmp(a.1));
    println!("{:?}", count);

    count.iter().take(3).fold(1, |acc, x| acc * x.0).to_string()
}

fn part2(input: &str) -> String {
    let nums: Vec<u32> = input.lines().map(|x| x.parse::<u32>().unwrap()).collect();

    let mut count: HashMap<u32, u32> = HashMap::new();
    for num in nums {
        let value = count.entry(num).or_default();
        *value += 1;
    }

    let mut count: Vec<_> = count.iter().collect();
    count.sort_by(|a, b| a.1.cmp(b.1));
    println!("{:?}", count);

    count.iter().take(3).fold(1, |acc, x| acc * x.0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_01.rs"));
    }

    #[test]
    fn part1_example() {
        for example in examples::EXAMPLES {
            assert_eq!(part1(example), "186276");
        }
    }

    #[test]
    fn part2_example() {
        for example in examples::EXAMPLES {
            assert_eq!(part2(example), "193050");
        }
    }
}
