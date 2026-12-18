use std::{env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "2".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    todo!("solve day 2, part 1")
}

fn part2(input: &str) -> String {
    todo!("solve day 2, part 2")
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_02.rs"));
    }

    #[test]
    fn part1_example() {
        for example in examples::EXAMPLES {
            assert_eq!(part1(example), "TODO");
        }
    }

    #[test]
    fn part2_example() {
        for example in examples::EXAMPLES {
            assert_eq!(part2(example), "TODO");
        }
    }
}
