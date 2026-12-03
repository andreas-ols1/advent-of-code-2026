use std::collections::BTreeSet;

advent_of_code::solution!(3);

fn get_tree_positions(input: &str) -> BTreeSet<(i64, i64)> {
    let grid = input.lines();
    let n = grid.clone().next().unwrap().len();
    grid.flat_map(|s| s.chars())
        .enumerate()
        .filter(|(_, c)| *c == '#')
        .map(move |(i, _)| ((i / n) as i64, (i % n) as i64))
        .collect()
}

fn add_vectors(v1: (i64, i64), v2: (i64, i64)) -> (i64, i64) {
    (v1.0 + v2.0, v1.1 + v2.1)
}

fn square_from_here(here: (i64, i64), vect: (i64, i64), all_trees: &BTreeSet<(i64, i64)>) -> bool {
    let vect_rot = (vect.1, -vect.0);
    let points = [
        here,
        add_vectors(here, vect),
        add_vectors(here, vect_rot),
        add_vectors(here, add_vectors(vect, vect_rot)),
    ];
    points.iter().all(|t| all_trees.contains(t))
}

pub fn part_one(input: &str) -> Option<u64> {
    let all_trees = get_tree_positions(input);
    let mut res: u64 = 0;
    for tree in all_trees.iter() {
        let same_line = all_trees.iter().filter(|x| tree.0 == x.0 && tree.1 < x.1);
        for tree2 in same_line {
            let side_len = tree2.1 - tree.1;
            res += square_from_here(*tree, (0, side_len), &all_trees) as u64;
        }
    }
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let all_trees = get_tree_positions(input);
    let mut res: u64 = 0;
    for tree in all_trees.iter() {
        let the_rest = all_trees.iter().filter(|x| tree.0 <= x.0 && tree.1 < x.1);
        for tree2 in the_rest {
            let direction_vector = (tree2.0 - tree.0, tree2.1 - tree.1);
            res += square_from_here(*tree, direction_vector, &all_trees) as u64;
        }
    }
    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
