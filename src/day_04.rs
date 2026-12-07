use crate::read_file;

pub fn run(input_file: &str) {
    println!("\n---------- DAY 03 ----------");

    let input = read_file(input_file);
    let barcodes = parse_input(&input);

    let result1 = part_01(&barcodes);
    println!("résultat partie 1 : {result1}");

    let input = read_file(input_file).replace('\n', "");
    let barcodes2 = parse_input(&input);

    let result2 = part_01(&barcodes2);
    println!("résultat partie 2 : {result2}");
}

fn parse_input(input: &str) -> Vec<&str> {
    let res = input.lines().map(|l| l.trim()).collect();
    res
}

fn code(s: &str) -> usize {
    for l in 1..=s.len() {
        let mut ok = true;
        let mut v = vec!['?'; l];
        for (i, c) in s.chars().enumerate() {
            if c == '?' {
                continue;
            };
            if v[i % l] == c {
                continue;
            };
            if v[i % l] == '?' {
                v[i % l] = c;
                continue;
            };
            ok = false;
            break;
        }
        if ok {
            return l;
        };
    }

    1
}

pub fn part_01(barcodes: &[&str]) -> usize {
    barcodes.into_iter().map(|s| code(s)).sum()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn examples_are_ok() {
        let input = "rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";

        let input2 = "rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
        ";

        let barcodes = parse_input(&input);
        assert_eq!(part_01(&barcodes), 16);

        let input3: String = input2.lines().map(str::trim).collect();

        let barcodes2 = parse_input(&input3);

        assert_eq!(part_01(&barcodes2), 16);
    }
}
