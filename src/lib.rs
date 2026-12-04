use std::{
    io::{self, Read},
    time::{Duration, Instant},
};

pub fn input() -> io::Result<String> {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s)?;
    Ok(s)
}

pub fn time<P, T>(f: fn(P) -> T, param: P) -> (T, Duration) {
    let start = Instant::now();
    let res = f(param);
    (res, start.elapsed())
}

pub fn time_plus<P, T>(f: fn(P) -> T, param: P, extra: Duration) -> (T, Duration) {
    let (ret, dur) = time(f, param);
    (ret, dur + extra)
}
