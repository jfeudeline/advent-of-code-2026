use std::fs;

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;

fn read_file(input_file: &str) -> String {
    fs::read_to_string(input_file).expect("Should have been able to read the file")
}
