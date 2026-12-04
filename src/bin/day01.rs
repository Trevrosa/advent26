use std::{collections::HashMap, time::Instant};

use advent26::{input, time_plus};

fn main() -> anyhow::Result<()> {
    let input = input()?;

    let start = Instant::now();
    let mut nums: HashMap<&str, u32> = HashMap::new();
    for line in input.lines() {
        let count = nums.entry(line).or_default();
        *count += 1;
    }
    let mut nums: Vec<(&str, u32)> = nums.into_iter().collect();
    nums.sort_by_key(|a| a.1);
    let extra = start.elapsed();

    dbg!(time_plus(part1, &nums, extra));
    dbg!(time_plus(part2, &nums, extra));

    Ok(())
}

fn part1(nums: &[(&str, u32)]) -> (Vec<u32>, u32) {
    // nums is sorted in ascending order, meaning the largest 3 items are the last 3.
    let most: Vec<u32> = nums
        .iter()
        .rev()
        .take(3)
        .flat_map(|(num, _count)| num.parse())
        .collect();

    (
        most.clone(),
        most.into_iter().reduce(|acc, num| acc * num).unwrap(),
    )
}

fn part2(nums: &[(&str, u32)]) -> (Vec<u32>, u32) {
    // nums is sorted in ascending order, meaning the smallest 3 items are the first 3.
    let least: Vec<u32> = nums
        .iter()
        .take(3)
        .flat_map(|(num, _count)| num.parse())
        .collect();

    (
        least.clone(),
        least.into_iter().reduce(|acc, num| acc * num).unwrap(),
    )
}
