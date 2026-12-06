use crate::read_file;

const N: usize = "roygbv".len();

pub fn run(input_file: &str) {
    println!("\n---------- DAY 02 ----------");
    let mut contents = parse_input(input_file);
    let result1 = part_01(&contents);
    println!("résultat partie 1 : {result1}");
    let result2 = part_02(&mut contents);
    println!("résultat partie 2 : {result2}");
}

fn parse_input(input_file: &str) -> Vec<char> {
    read_file(input_file)
        .chars()
        .filter(|&c| !c.is_ascii_whitespace())
        .collect()
}

fn position(c: char) -> Option<usize> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn next_position(c: char) -> usize {
    position(c).unwrap_or_else(|| panic!("caractère inattendu : {c:?}"))
}

fn rank(c: char) -> usize {
    (N - next_position(c)) % N
}

fn distance(chars: impl Iterator<Item = char>) -> usize {
    let mut total = 0;
    let mut previous = 0;
    for c in chars {
        let next = next_position(c);
        let mv = (N + next - previous) % N;
        total += if mv == 0 { N } else { mv };
        previous = next;
    }
    total
}

pub fn part_01(chars: &[char]) -> usize {
    distance(chars.iter().copied())
}

pub fn part_02(chars: &mut [char]) -> usize {
    chars.sort_by_key(|&c| rank(c));
    distance(chars.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn examples_are_ok() {
        assert_eq!(part_01(&chars("roygbv")), 11);
        assert_eq!(part_01(&chars("vbgyor")), 30);
        assert_eq!(part_01(&chars("vvvvvv")), 35);
        assert_eq!(part_02(&mut chars("rybryb")), 32);
        assert_eq!(part_02(&mut chars("vrvbvg")), 33);
        assert_eq!(part_02(&mut chars("groovyyoyo")), 55);
        assert_eq!(part_02(&mut chars("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn empty_is_zero() {
        assert_eq!(part_01(&[]), 0);
        assert_eq!(part_02(&mut []), 0);
    }
}
