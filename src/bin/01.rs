use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

fn ids_by_frequency(input: &str) -> Option<Vec<u64>> {
    let counts = input
        .lines()
        .try_fold(HashMap::<u64, usize>::new(), |mut acc, line| {
            *acc.entry(line.parse().ok()?).or_default() += 1;
            Some(acc)
        })?;

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));

    Some(ranked.into_iter().map(|(id, _)| id).collect())
}

pub fn part_one(input: &str) -> Option<u64> {
    ids_by_frequency(input).map(|ids| ids.iter().take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    ids_by_frequency(input).map(|ids| ids.iter().rev().take(3).product())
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
