mod day1;

fn main() {
    let Some(arg) = std::env::args().nth(1) else {
        println!("Usage: cargo run --release -- 1a");
        return;
    };

    let start = std::time::Instant::now();

    let ans = match arg.as_str() {
        "1a" => day1::day_1a(),
        "1b" => day1::day_1b(),
        other => {
            println!("Unknown problem number {other}");
            return;
        }
    };

    let elapsed = start.elapsed();

    println!("{ans}");
    println!("Elapsed time: {} ms", elapsed.as_millis());
}
