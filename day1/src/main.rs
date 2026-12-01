use std::{collections::HashMap, iter};

fn get_buckets(nums: &[u32]) -> Option<Vec<Vec<u32>>> {
    if nums.len() < 3 {
        return None;
    }

    let mut counter = HashMap::with_capacity(nums.len());

    for &num in nums.iter() {
        let count: &mut u32 = counter.entry(num).or_default();
        *count += 1;
    }

    let &max_count = counter.values().max().unwrap();
    let mut buckets: Vec<Vec<u32>> = iter::repeat_n(Vec::new(), (max_count + 1) as usize).collect();

    for (num, count) in counter.into_iter() {
        let bucket = &mut buckets[count as usize];
        bucket.push(num);
    }

    Some(buckets)
}

fn top_3_most_frequent(nums: &[u32]) -> Option<[u32; 3]> {
    let mut results = Vec::with_capacity(3);

    for bucket in get_buckets(nums)?.into_iter().rev() {
        for num in bucket.into_iter() {
            results.push(num);

            if results.len() == 3 {
                return Some(results.try_into().unwrap());
            }
        }
    }

    unreachable!("This loop should always return for lists with at least 3 elements")
}

fn top_3_least_frequent(nums: &[u32]) -> Option<[u32; 3]> {
    let mut results = Vec::with_capacity(3);

    for bucket in get_buckets(nums)?.into_iter() {
        for num in bucket.into_iter() {
            results.push(num);

            if results.len() == 3 {
                return Some(results.try_into().unwrap());
            }
        }
    }

    unreachable!("This loop should always return for lists with at least 3 elements")
}

fn solve_part_1(ids: &[u32]) -> Option<u32> {
    top_3_most_frequent(ids).map(|top_3| top_3[0] * top_3[1] * top_3[2])
}

fn solve_part_2(ids: &[u32]) -> Option<u32> {
    top_3_least_frequent(ids).map(|bottom_3| bottom_3[0] * bottom_3[1] * bottom_3[2])
}

const INPUT: &str = include_str!("../../inputs/day1/input.txt");

fn main() {
    let ids: Vec<u32> = INPUT.lines().map(|line| line.parse().unwrap()).collect();

    println!("Solution to part 1: {}", solve_part_1(&ids).unwrap());
    println!("Solution to part 2: {}", solve_part_2(&ids).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: [u32; 0] = [];
    const NOT_ENOUGH: [u32; 2] = [57, 55];
    const VALID: [u32; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn test_top_3() {
        assert!(top_3_most_frequent(&EMPTY).is_none());
        assert!(top_3_most_frequent(&NOT_ENOUGH).is_none());

        let top_3 = top_3_most_frequent(&VALID).unwrap();

        assert!(top_3.contains(&76));
        assert!(top_3.contains(&57));
        assert!(top_3.contains(&43));
    }

    #[test]
    fn test_solution_part_1() {
        assert!(solve_part_1(&EMPTY).is_none());
        assert!(solve_part_1(&NOT_ENOUGH).is_none());
        assert_eq!(solve_part_1(&VALID), Some(186276));
    }

    #[test]
    fn test_bottom_3() {
        assert!(top_3_least_frequent(&EMPTY).is_none());
        assert!(top_3_least_frequent(&NOT_ENOUGH).is_none());

        let bottom_3 = top_3_least_frequent(&VALID).unwrap();

        assert!(bottom_3.contains(&45));
        assert!(bottom_3.contains(&78));
        assert!(bottom_3.contains(&55));
    }

    #[test]
    fn test_solution_part_2() {
        assert!(solve_part_2(&EMPTY).is_none());
        assert!(solve_part_2(&NOT_ENOUGH).is_none());
        assert_eq!(solve_part_2(&VALID), Some(193050));
    }
}
