use std::collections::HashMap;
use std::fs;

pub fn run(input_file: &str) {
    println!("\n---------- DAY 01 ----------");

    let contents = parse_input(input_file);
    let counts = sorted_counts(&contents);

    let result1 = part_01(&counts);
    println!("résultat partie 1 : {result1}");

    let result2 = part_02(&counts);
    println!("résultat partie 2 : {result2}");
}

fn parse_input(input_file: &str) -> String {
    fs::read_to_string(input_file).expect("Should have been able to read the file")
}

fn sorted_counts(contents: &str) -> Vec<(&str, i32)> {
    let mut counts = HashMap::new();

    for number in contents.lines() {
        let count = counts.entry(number).or_insert(0);
        *count += 1;
    }

    let mut counts: Vec<(&str, i32)> = counts.into_iter().collect();
    counts.sort_by_key(|&(_, value)| value);
    counts
}

pub fn part_01(counts: &Vec<(&str, i32)>) -> String {
    let mut mul = 1;
    let l = counts.len();
    for (key, _) in &counts[(l - 3)..l] {
        let n: usize = key.parse().unwrap();
        mul *= n;
    }
    mul.to_string()
}

pub fn part_02(counts: &Vec<(&str, i32)>) -> String {
    let mut mul = 1;
    for (key, _) in &counts[0..3] {
        let n: usize = key.parse().unwrap();
        mul *= n;
    }
    mul.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_are_ok() {
        let contents = parse_input("data/example_day_01.txt");
        let counts = sorted_counts(&contents);
        assert_eq!(part_01(&counts), "186276");
        assert_eq!(part_02(&counts), "193050")
    }
}
