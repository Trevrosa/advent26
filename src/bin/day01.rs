use std::collections::HashMap;

use advent26::input;

fn main() -> anyhow::Result<()> {
    let mut nums: HashMap<&str, u32> = HashMap::new();

    let input = input()?;
    for line in input.lines() {
        let count = nums.entry(line).or_default();
        *count += 1;
    }
    let mut nums: Vec<(&str, u32)> = nums.into_iter().collect();
    nums.sort_by_key(|a| a.1);

    part1(&nums);
    part2(&nums);

    Ok(())
}

fn part1(nums: &[(&str, u32)]) {
    // nums is sorted in ascending order, meaning the largest 3 items are the last 3.
    let most: Vec<u32> = nums
        .iter()
        .rev()
        .take(3)
        .flat_map(|(num, _count)| num.parse())
        .collect();
    println!("{most:?}");
    println!("{}", most.into_iter().reduce(|acc, num| acc * num).unwrap());
}

fn part2(nums: &[(&str, u32)]) {
    // nums is sorted in ascending order, meaning the smallest 3 items are the first 3.
    let least: Vec<u32> = nums
        .iter()
        .take(3)
        .flat_map(|(num, _count)| num.parse())
        .collect();
    println!("{least:?}");
    println!(
        "{}",
        least.into_iter().reduce(|acc, num| acc * num).unwrap()
    );
}
