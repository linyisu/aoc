use core::fmt;
use std::{collections::HashMap, env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "7".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn offset(self, delta: Point) -> Point {
        Self {
            x: self.x + delta.x,
            y: self.y + delta.y,
        }
    }

    fn mid_point(self, point: Point) -> Point {
        Self {
            x: (self.x + point.x) / 2,
            y: (self.y + point.y) / 2,
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl From<&str> for Point {
    fn from(value: &str) -> Self {
        let (a, b) = value.split_once(',').unwrap();

        Self {
            x: a.parse::<i32>().unwrap(),
            y: b.parse::<i32>().unwrap(),
        }
    }
}

#[derive(Clone, Debug)]
enum Input {
    At(String, Point),
    From(String, String, Point),
    Between(String, String, String),
}

impl From<&str> for Input {
    fn from(value: &str) -> Self {
        let v: Vec<_> = value.split_whitespace().collect();
        let &first = v.first().unwrap();
        let &last = v.last().unwrap();
        if value.contains("at") {
            Self::At(first.to_string(), last.into())
        } else if value.contains("from") {
            let &middle = v.get(2).unwrap();
            Self::From(first.to_string(), last.to_string(), middle.into())
        } else {
            let &middle = v.get(3).unwrap();
            Self::Between(first.to_string(), middle.to_string(), last.to_string())
        }
    }
}

fn part1(input: &str) -> String {
    let inputs: Vec<_> = input.lines().map(Input::from).collect();
    let mut coordinates: HashMap<String, Point> = HashMap::new();

    while !coordinates.contains_key("SHOVEL") {
        for input in &inputs {
            match input {
                Input::At(name, point) => {
                    coordinates.insert(name.to_string(), *point);
                }
                Input::From(name, name_a, delta) => {
                    if let Some(&cord_a) = coordinates.get(name_a) {
                        coordinates.insert(name.to_string(), cord_a.offset(*delta));
                    }
                }
                Input::Between(name, name_a, name_b) => {
                    if let (Some(&cord_a), Some(&cord_b)) =
                        (coordinates.get(name_a), coordinates.get(name_b))
                    {
                        coordinates.insert(name.to_string(), cord_a.mid_point(cord_b));
                    }
                }
            }
        }
    }

    coordinates.get("SHOVEL").unwrap().to_string()
}

fn part2(input: &str) -> String {
    todo!("solve day 7, part 2")
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_07.rs"));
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
