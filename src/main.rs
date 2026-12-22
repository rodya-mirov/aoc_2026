#![allow(clippy::needless_range_loop)]
#![allow(clippy::implicit_saturating_sub)]

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    let Some(arg) = std::env::args().nth(1) else {
        println!("Usage: cargo run --release -- 1a");
        return;
    };

    let start = std::time::Instant::now();

    let ans = match arg.as_str() {
        "1a" => day1::day_1a(),
        "1b" => day1::day_1b(),
        "2a" => day2::day_2a(),
        "2b" => day2::day_2b(),
        "3a" => day3::day_3a(),
        "3b" => day3::day_3b(),
        "4a" => day4::day_4a(),
        "4b" => day4::day_4b(),
        "5a" => day5::day_5a(),
        "5b" => day5::day_5b(),
        "6a" => day6::day_6a(),
        "6b" => day6::day_6b(),
        "7a" => day7::day_7a(),
        "7b" => day7::day_7b(),
        "8a" => day8::day_8a(),
        "8b" => day8::day_8b(),
        "9a" => day9::day_9a(),
        "9b" => day9::day_9b(),
        other => {
            println!("Unknown problem number {other}");
            return;
        }
    };

    let elapsed = start.elapsed();

    println!("{ans}");
    println!("Elapsed time: {} ms", elapsed.as_millis());
}
