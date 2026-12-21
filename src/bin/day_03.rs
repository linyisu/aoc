use std::{env, fs};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "3".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[derive(PartialEq)]
struct Point {
    x: usize,
    y: usize,
}

fn part1(input: &str) -> String {
    let map: Vec<_> = input.lines().map(|line| line.to_string()).collect();
    let mut points: Vec<Point> = Vec::new();

    for x in 0..map.len() {
        for y in 0..map[0].len() {
            if map[x].as_bytes()[y] == b'#' {
                points.push(Point { x, y });
            }
        }
    }

    let mut ans = 0;
    for pa in &points {
        for pb in &points {
            if pa == pb {
                continue;
            }
            if pa.x != pb.x || pa.y > pb.y {
                continue;
            }

            let len = pb.y - pa.y;
            let pc = Point {
                x: pa.x + len,
                y: pa.y,
            };
            let pd = Point {
                x: pa.x + len,
                y: pa.y + len,
            };

            if points.contains(&pc) && points.contains(&pd) {
                ans += 1;
            }
        }
    }

    ans.to_string()
}

fn part2(input: &str) -> String {
    let map: Vec<_> = input.lines().map(|line| line.to_string()).collect();
    let mut points: Vec<Point> = Vec::new();

    for x in 0..map.len() {
        for y in 0..map[0].len() {
            if map[x].as_bytes()[y] == b'#' {
                points.push(Point { x, y });
            }
        }
    }

    let mut ans = 0;
    for pa in &points {
        for pb in &points {
            if pa == pb {
                continue;
            }

            let dx = pb.x - pa.x;
            let dy = pb.y - pa.y;
            let pc = Point {
                x: pa.x - dx,
                y: pa.y + dy,
            };
            let pd = Point {
                x: pb.x - dx,
                y: pb.y + dy,
            };

            if points.contains(&pc) && points.contains(&pd) {
                ans += 1;
            }
        }
    }

    ans.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_03.rs"));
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
