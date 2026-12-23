use std::{
    collections::{HashMap, HashSet, VecDeque},
    env, fs,
};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "6".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.lines().for_each(|line| {
        let (a, bs) = line.split_once('-').unwrap();
        let a = a.parse::<usize>().unwrap();
        let bs: Vec<_> = bs
            .split(',')
            .into_iter()
            .map(|b| b.parse::<usize>().unwrap())
            .collect();

        for b in bs {
            graph.entry(a).or_insert(HashSet::new()).insert(b);
            graph.entry(b).or_insert(HashSet::new()).insert(a);
        }
    });

    let mut boundaries: VecDeque<_> = graph
        .iter()
        .filter_map(|(a, b)| if b.len() < 4 { Some(a) } else { None })
        .collect();

    let mut visited: HashMap<usize, bool> = HashMap::new();
    for &boundary in &boundaries {
        visited.insert(*boundary, true);
    }

    let mut ans = 0;
    while !boundaries.is_empty() {
        ans = *boundaries.pop_front().unwrap();
        for node in graph.get(&ans).unwrap() {
            if visited.get(node).is_some() {
                continue;
            } else {
                visited.insert(*node, true);
                boundaries.push_back(node);
            }
        }
    }

    ans.to_string()
}

fn part2(input: &str) -> String {
    todo!("solve day 6, part 2")
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_06.rs"));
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
