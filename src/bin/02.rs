use std::collections::HashMap;

use advent_of_code::CountableExt;

advent_of_code::solution!(2);

const COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn build_distance_map() -> HashMap<char, HashMap<char, usize>> {
    let mut res = HashMap::new();
    for (i, color) in COLORS.iter().enumerate() {
        let mut tmp = HashMap::new();
        for j in 1..7 {
            tmp.insert(COLORS[(i + j) % 6], j);
        }
        res.insert(*color, tmp);
    }
    res
}

fn get_move_with_max_dist(
    curr: &char,
    dists: &HashMap<char, HashMap<char, usize>>,
    counts: &HashMap<char, usize>,
) -> char {
    let mut options = dists[curr].clone();
    let avail: Vec<char> = counts
        .keys()
        .copied()
        .filter(|k| can_move(k, counts))
        .collect();
    options.retain(|k, &mut _v| avail.contains(k));
    *options.iter().max_by_key(|(_, v)| *v).unwrap().0
}

fn can_move(c: &char, counts: &HashMap<char, usize>) -> bool {
    counts.contains_key(c)
}

fn do_move(
    curr: &char,
    c: &char,
    dists: &HashMap<char, HashMap<char, usize>>,
    counts: &mut HashMap<char, usize>,
) -> usize {
    *counts.get_mut(c).unwrap() -= 1;
    if counts[c] == 0 {
        counts.remove(c);
    }
    dists[curr][c]
}

pub fn part_one(input: &str) -> Option<u64> {
    let dists = build_distance_map();
    println!("{:?}", dists);
    let res = input
        .trim()
        .chars()
        .fold(('r', 0usize), |(curr, acc), c| (c, acc + dists[&curr][&c]));
    Some(res.1 as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = input.trim().chars();
    let mut counts = program.counts();
    let dists = build_distance_map();

    let mut curr = 'r';
    let mut sum = 0;

    while !counts.is_empty() {
        let best = get_move_with_max_dist(&curr, &dists, &counts);
        sum += do_move(&curr, &best, &dists, &mut counts);
        curr = best;
    }

    Some(sum as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
