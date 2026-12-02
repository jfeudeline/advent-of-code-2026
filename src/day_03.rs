use std::fs;

pub fn run(input_file: &str) {
    println!("\n---------- DAY 03 ----------");

    let contents = parse_input(input_file);

    let common = calculate_common(&contents);

    let result1 = part_01(&common);
    println!("résultat partie 1 : {result1}");

    let result2 = part_02(&common);
    println!("résultat partie 2 : {result2}");
}

fn parse_input(input_file: &str) -> String {
    fs::read_to_string(input_file).expect("Should have been able to read the file")
}

fn calculate_common(contents: &str) -> &str {
    contents
}

pub fn part_01(common: &str) -> String {
    common.to_string()
}

pub fn part_02(common: &str) -> String {
    common.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_are_ok() {
        let contents = parse_input("data/example_day_03.txt");
        let common = calculate_common(&contents);
        assert_eq!(part_01(&common), "");
        assert_eq!(part_02(&common), "")
    }
}
