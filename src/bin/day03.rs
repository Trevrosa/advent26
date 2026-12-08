use std::time::Instant;

use advent26::{input, time};

fn main() -> anyhow::Result<()> {
    let input = input()?;

    let processing = Instant::now();
    // only deal with unix line endings
    let input: Vec<char> = input.replace('\r', "").chars().collect();
    dbg!(processing.elapsed());

    dbg!(time(part1, &input));
    dbg!(time(part2, &input));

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

fn part2(input: &[char]) -> u32 {
    let grid = input.iter().take_while(|c| **c != '\n').count() + 1;

    let mut squares = 0;
    'lines: for (i, &char) in input.iter().enumerate() {
        if char != '#' {
            continue;
        }

        for lines in 0..((input.len() - i) / grid) {
            let rest_of_line = input[i + lines * grid + 1..]
                .iter()
                .take_while(|c| **c != '\n');
            for (col, &char) in rest_of_line.enumerate() {
                if char != '#' {
                    continue;
                }
                // down `col` lines, left `lines` cols
                let offset = col * grid - lines;
                // from `grid[i]`
                let bot_left = i + offset;
                // from `grid[top_right]`
                let bot_right = (i + lines * grid + col) + offset;
                if input.len() > bot_right.max(bot_left)
                    && input[bot_left] == '#'
                    && input[bot_right] == '#'
                {
                    squares += 1;
                    continue 'lines;
                }
            }
        }
    }

    squares
}
