advent_of_code::solution!(1);
use ::std::collections::HashMap;
use std::collections::BinaryHeap;

pub fn preprocess_day(s: &str) -> impl Iterator<Item = usize> {
    s.trim().split("\n").map(|i| i.parse::<usize>().unwrap())
}

pub fn count_occurences(nums: impl Iterator<Item = usize>) -> HashMap<usize, usize> {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for i in nums {
        *counts.entry(i).or_default() += 1;
    }
    counts
}

pub fn product(nums: &Vec<usize>) -> usize {
    let mut prod: usize = 1;
    for x in nums {
        prod *= x;
    }
    prod
}

pub fn heapify_by_value(entries: HashMap<usize, usize>, min: bool) -> BinaryHeap<(usize, usize)> {
    let mut heap = BinaryHeap::new();
    for (k, v) in entries.iter() {
        if !min {
            heap.push((*v, *k))
        } else {
            heap.push((usize::MAX - *v, *k));
        }
    }
    heap
}

pub fn top_k(k: usize, heap: &mut BinaryHeap<(usize, usize)>) -> Vec<usize> {
    let mut top_k = Vec::new();
    for _ in 0..k {
        let el = heap.pop();
        top_k.push(el.unwrap().1);
    }
    top_k
}

pub fn part_one(input: &str) -> Option<u64> {
    let nums = preprocess_day(input);
    let counts: HashMap<usize, usize> = count_occurences(nums);
    let mut heap = heapify_by_value(counts, false);
    let top_3 = top_k(3, &mut heap);
    let prod = product(&top_3);
    Some(prod as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let nums = preprocess_day(input);
    let counts: HashMap<usize, usize> = count_occurences(nums);
    let mut heap = heapify_by_value(counts, true);
    let bottom_3 = top_k(3, &mut heap);
    let prod = product(&bottom_3);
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
