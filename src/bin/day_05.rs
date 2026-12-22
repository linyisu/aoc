use std::{
    collections::{HashSet, VecDeque},
    env, fs,
};

fn main() {
    let input = env::args().nth(1).unwrap_or_else(|| "5".to_string());
    let day = input.parse::<u8>().expect("day must be a number");
    let input = fs::read_to_string(format!("inputs/day_{:02}.txt", day))
        .expect("could not read input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[derive(Clone, Debug)]
enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Operation {
    fn press(&self, num: u32) -> u32 {
        match self {
            Self::Append(a) => num * 10 + (*a as u32),
            Self::Multiply(a) => num * (*a as u32),
            Self::Divide(a) => num / (*a as u32),
            Self::Replace(a, b) => num
                .to_string()
                .replace((b'0' + a) as char, &((b'0' + b) as char).to_string())
                .parse::<u32>()
                .unwrap(),
            Self::Oct => format!("{num:o}").parse::<u32>().unwrap(),
            Self::Bksp => num / 10,
        }
    }

    fn press2(&self, num: u32) -> u32 {
        let res = self.press(num);

        if res >= 10000 { num } else { res }
    }
}

impl From<&str> for Operation {
    fn from(value: &str) -> Self {
        let value: Vec<_> = value
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .chars()
            .collect();

        match value.as_slice() {
            [a] => Self::Append(*a as u8 - b'0'),
            ['*', a] => Self::Multiply(*a as u8 - b'0'),
            ['/', a] => Self::Divide(*a as u8 - b'0'),
            [a, '-', '>', b] => Self::Replace(*a as u8 - b'0', *b as u8 - b'0'),
            ['o', 'c', 't'] => Self::Oct,
            ['b', 'k', 's', 'p'] => Self::Bksp,
            _ => unreachable!(),
        }
    }
}

fn get_all(operations: &[Operation]) -> Vec<Vec<Operation>> {
    const LEN: usize = 3;
    let mut res = Vec::new();
    let mut path = Vec::with_capacity(LEN);

    fn dfs(operations: &[Operation], path: &mut Vec<Operation>, res: &mut Vec<Vec<Operation>>) {
        if !path.is_empty() {
            res.push(path.clone());
        }
        if path.len() == LEN {
            return;
        }

        for i in 0..operations.len() {
            path.push(operations[i].clone());
            dfs(operations, path, res);
            path.pop();
        }
    }

    dfs(operations, &mut path, &mut res);
    res
}

fn part1(input: &str) -> String {
    let operations: Vec<_> = input.split_whitespace().map(Operation::from).collect();
    let all = get_all(&operations);

    all.iter()
        .map(|operations| operations.iter().fold(0, |acc, x| x.press(acc)))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum::<u32>()
        .to_string()
}

fn part2(input: &str) -> String {
    let operations: Vec<Operation> = input.split_whitespace().map(Operation::from).collect();

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(0u32);
    queue.push_back(0u32);

    while let Some(cur) = queue.pop_front() {
        for op in &operations {
            let next = op.press2(cur);
            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited.into_iter().map(u64::from).sum::<u64>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    mod examples {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/day_05.rs"));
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
