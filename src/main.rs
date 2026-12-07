use advent_of_code_2026::{day_01, day_02, day_03, day_04};

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let input_file = format!("data/input_day_{}.txt", args[1]);

    match args[1].as_str() {
        "01" => day_01::run(&input_file),
        "02" => day_02::run(&input_file),
        "03" => day_03::run(&input_file),
        "04" => day_04::run(&input_file),
        _ => panic!("non valid argument !"),
    }
}
