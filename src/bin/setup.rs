use std::{env, fs::File, io, path::Path};

use anyhow::Context;

fn main() -> anyhow::Result<()> {
    let bin = Path::new(file!()).parent().unwrap();
    let inputs = bin
        .parent()
        .and_then(|s| s.parent())
        .unwrap()
        .join("inputs");
    let session = format!(
        "session={}",
        env::var("AOC_SESSION").context("no aoc session")?
    );

    for file in bin.read_dir()? {
        let file = file?.file_name();
        let file = file.to_string_lossy();

        if !file.starts_with("day") {
            continue;
        }

        // dayXX.rs
        // parse to remove leading 0
        let day: u32 = file[3..=4].parse()?;
        let url = format!("https://adventofcode.com/2026/day/{day}/input");

        let output = inputs.join(file.replace("rs", "txt"));
        if output.try_exists().is_ok_and(|e| e) {
            println!("day {day} exists");
            continue;
        }

        let resp = ureq::get(url).header("cookie", &session).call()?;
        if resp.status().is_success() {
            let mut writer = File::create(output)?;
            let mut body = resp.into_body().into_reader();
            io::copy(&mut body, &mut writer)?;
            println!("got day {day}!");
        } else {
            println!("failed to get day {day}: {}", resp.status());
        }
    }

    println!("done");

    Ok(())
}
