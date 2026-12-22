use std::{env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "4".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    input
        .lines()
        .filter_map(|line| {
            let chars: Vec<_> = line.chars().collect();
            (1..=line.len()).find(|&x| {
                !chars
                    .chunks(x)
                    .fold(vec!['?'; x], |mut acc, cur| {
                        for (a, &b) in acc.iter_mut().zip(cur) {
                            *a = match (*a, b) {
                                (a, b) if a == b => a,
                                ('?', b) => b,
                                (a, '?') => a,
                                _ => 'x',
                            };
                        }

                        acc
                    })
                    .contains(&'x')
            })
        })
        .sum::<usize>()
        .to_string()
}

fn part2(input: &str) -> String {
    let chars: Vec<_> = input.lines().collect::<Vec<_>>().concat().chars().collect();

    println!("{:?}", chars);
    (1..=chars.len())
        .find(|&x| {
            !chars
                .chunks(x)
                .fold(vec!['?'; x], |mut acc, cur| {
                    for (a, &b) in acc.iter_mut().zip(cur) {
                        *a = match (*a, b) {
                            (a, b) if a == b => a,
                            ('?', b) => b,
                            (a, '?') => a,
                            _ => 'x',
                        };
                    }

                    acc
                })
                .contains(&'x')
        })
        .unwrap()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_04.rs"));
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
