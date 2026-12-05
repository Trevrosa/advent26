use std::time::Instant;

use advent26::{input, time};

fn main() -> anyhow::Result<()> {
    let input = input()?;

    let processing = Instant::now();
    let input: Vec<char> = input.trim_end().chars().collect();
    dbg!(processing.elapsed());

    dbg!(time(part1, &input));
    dbg!(time(part2, &input));

    Ok(())
}

#[inline]
const fn num(char: char) -> u32 {
    match char {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => unreachable!(),
    }
}

fn part1(input: &[char]) -> u32 {
    let mut dist = 0;
    let mut cur = num('r');
    for &waypoint in input {
        let next = num(waypoint);
        if cur < next {
            // if, e.g, we are on 'r', with the instruction 'o',
            // num('r') < num('o'), so:
            dist += next - cur;
        } else {
            dist += 6 - (cur - next);
        }
        cur = next;
    }
    dist
}

fn part2(input: &[char]) -> u32 {
    // the max value is 'v'
    let mut map: [u32; num('v') as usize] = [0; _];

    for &char in input {
        map[num(char) as usize - 1] += 1;
    }

    let mut dist = 0;
    for count in map.iter().filter(|c| **c > 0) {
        // we put the program in r...v..b..g..y..o
        // so that there is distance 6 per character
        dist += 6 * count;
        // but we need to account for the transition between characters
        // e.g r->v v->b, which is always distance 1 away
        dist -= 1;
    }
    dist
}
