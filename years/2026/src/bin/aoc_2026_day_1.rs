use std::cmp::Ordering;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../input/day_1.txt");

fn main() {
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}

pub fn part_1(input: &str) -> usize {
    product(input, |a, b| b.1.cmp(&a.1))
}

pub fn part_2(input: &str) -> usize {
    product(input, |a, b| a.1.cmp(&b.1))
}

fn product<S>(input: &str, sort_by: S) -> usize
    where S : FnMut(&(usize, usize), &(usize, usize)) -> Ordering
{
    let mut values: Vec<(usize, usize)> = input.lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold(HashMap::new(), |mut map, item| {
            *map.entry(item).or_insert(0) += 1usize;
            map
        })
        .into_iter()
        .collect();

    values.sort_by(sort_by);

    values[0..3].iter().map(|(key, _)| *key).product()
}

#[cfg(test)]
mod test {
    use crate::{part_1, part_2};

    const TEST_INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(TEST_INPUT), 186276);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2(TEST_INPUT), 193050);
    }
}
