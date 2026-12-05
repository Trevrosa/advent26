use std::time::Instant;

use advent26::{input, time};

fn main() -> anyhow::Result<()> {
    let input = input()?;

    let processing = Instant::now();
    // only deal with unix line endings
    let input: Vec<char> = input.replace('\r', "").chars().collect();
    dbg!(processing.elapsed());

    dbg!(time(part1, &input));
    // dbg!(time(part2, &input));

    Ok(())
}

fn part1(input: &[char]) -> u32 {
    // grid size including the newline
    let grid = input.iter().take_while(|c| **c != '\n').count() + 1;

    let mut count = 0;
    // for every pair of '#'s in a line, get their `distance`s and check if there is a '#' `distance` under both '#'s in the pair  
    for (i, &char) in input.iter().enumerate() {
        if char != '#' {
            continue;
        }

        let rest_of_line = input[i + 1..].iter().take_while(|c| **c != '\n');
        for (j, &char) in rest_of_line.enumerate() {
            if char != '#' {
                continue;
            }
            // the 0th char is 1 away
            let side_len = j + 1;
            let top_right = i + j;
            // +1 because `i` starts at 0 for the 1st char in a line
            let bot_right = top_right + grid * side_len + 1;
            let bot_left = bot_right - side_len;
            if input.len() > bot_right && input[bot_right] == '#' && input[bot_left] == '#' {
                count += 1;
            }
        }
    }
    count
}
