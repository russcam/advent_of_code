use std::iter::Iterator;

const INPUT: &str = include_str!("../../input/day_2.txt");

fn main() {
    println!("part 1: {}", part_1(INPUT));
    println!("part 2: {}", part_2(INPUT));
}

pub fn part_1(needle: &str) -> usize {
    let mut waypoints = "roygbv".to_string();
    let mut sum = 0;
    for c in needle.chars() {
        if let Some(index) = waypoints.find(c) {
            sum += if index == 0 { 6 } else { index };
            let mut c = waypoints.chars().collect::<Vec<_>>();
            c.rotate_left(index);
            waypoints = c.into_iter().collect::<String>();
        }
    }

    sum
}

pub fn part_2(input: &str) -> usize {
    let mut i : Vec<char> = input.chars().collect();
    let mut r = Vec::with_capacity(i.len());
    for c in "rvbgyo".chars() {
        while let Some(index) = i.iter().position(|&x| x == c) {
            i.remove(index);
            r.push(c);
        }
    }

    let rearranged: String = r.iter().collect();
    part_1(&rearranged)
}

#[cfg(test)]
mod test {
    use crate::{part_1, part_2};

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb"), 16);
        assert_eq!(part_1("roygbv"), 11);
        assert_eq!(part_1("vbgyor"), 30);
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}
