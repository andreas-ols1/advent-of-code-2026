advent_of_code::solution!(1);
use ::std::collections::HashMap;
use std::{cmp::Reverse, collections::BinaryHeap};

pub fn part_one(input: &str) -> Option<u64> {
    let nums = input
        .trim()
        .split("\n")
        .map(|i: &str| i.parse::<usize>().unwrap());
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for i in nums {
        *counts.entry(i).or_default() += 1;
    }

    let mut heap: BinaryHeap<(usize, usize)> = BinaryHeap::new();

    for (k, v) in counts.iter() {
        heap.push((*v, *k));
    }

    let mut top_3: Vec<usize> = Vec::new();
    for _ in 0..3 {
        let el = heap.pop();
        top_3.push(el.unwrap().1);
    }

    let mut prod: usize = 1;
    for num in top_3 {
        prod *= num
    }

    Some(prod as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums = input
        .trim()
        .split("\n")
        .map(|i: &str| i.parse::<usize>().unwrap());
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for i in nums {
        *counts.entry(i).or_default() += 1;
    }

    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();
    for (k, v) in counts.iter() {
        heap.push(Reverse((*v, *k)));
    }

    let mut bottom_3: Vec<usize> = Vec::new();
    for _ in 0..3 {
        let el: Option<Reverse<(usize, usize)>> = heap.pop();
        bottom_3.push(el.unwrap().0.1);
    }

    let mut prod: usize = 1;
    for num in bottom_3 {
        prod *= num
    }

    Some(prod as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
