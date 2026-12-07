use crate::read_file;

#[derive(Debug, PartialEq)]
pub struct Map(Vec<Vec<char>>);

impl Map {
    pub fn nrow(&self) -> usize {
        self.0.len()
    }

    pub fn ncol(&self) -> usize {
        self.0[0].len()
    }

    pub fn value(&self, i: usize, j: usize) -> char {
        self.0[j][i]
    }
}

pub fn run(input_file: &str) {
    println!("\n---------- DAY 03 ----------");

    let contents = parse_input(&read_file(input_file));

    let result1 = part_01(&contents);
    println!("résultat partie 1 : {result1}");

    let result2 = part_02(&contents);
    println!("résultat partie 2 : {result2}");
}

fn parse_input(input: &str) -> Map {
    Map(input.lines().map(|l| l.trim().chars().collect()).collect())
}

pub fn part_01(map: &Map) -> usize {
    let mut square_number = 0;
    for j in 0..(map.nrow() - 1) {
        for i in 0..(map.ncol() - 1) {
            if map.value(i, j) == '#' {
                let max = if i > j {
                    map.ncol()
                } else {
                    i + map.nrow() - j
                };
                for k in (i + 1)..max {
                    if (
                        map.value(k, j),
                        map.value(i, j + k - i),
                        map.value(k, j + k - i),
                    ) == ('#', '#', '#')
                    {
                        square_number += 1
                    }
                }
            }
        }
    }
    square_number
}

pub fn part_02(map: &Map) -> usize {
    let mut square_number = 0;
    for j in 0..(map.nrow() - 1) {
        for i in 0..(map.ncol() - 1) {
            if map.value(i, j) == '#' {
                let max_col = if i > j {
                    map.ncol()
                } else {
                    i + map.nrow() - j
                };
                for k in (i + 1)..max_col {
                    if (
                        map.value(k, j),
                        map.value(i, j + k - i),
                        map.value(k, j + k - i),
                    ) == ('#', '#', '#')
                    {
                        square_number += 1
                    }
                }

                for l in (j + 1)..(map.nrow() - 1) {
                    for m in 0..i {
                        if map.value(m, l) == '#' {
                            if m + l - j >= map.ncol() - 1 {
                                continue;
                            }
                            if i + l - j >= map.ncol() {
                                continue;
                            }
                            if l + i - m >= map.nrow() {
                                continue;
                            }
                            if j + i - m >= map.nrow() {
                                continue;
                            }
                            let third_point = map.value(m + l - j, l + i - m);
                            let fourth_point = map.value(i + l - j, j + i - m);

                            if (third_point, fourth_point) == ('#', '#') {
                                square_number += 1
                            }
                        }
                    }
                }
            }
        }
    }
    square_number
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    #[test]
    fn examples_are_ok() {
        //let contents = parse_input("data/example_day_03.txt");
        //
        let map_1 = "#...#
        .....
        .....
        .....
        #...#";

        let map_2 = ".#..#
        .....
        .....
        .#..#
        .....
";

        let map_3 = ".....
        .....
        .##..
        .##..
        .....
";

        let map_4 = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        let map_5 = "#..#
        .##.
        .##.
        #..#";

        let map_6 = "#...#
        .....
        ..#.#
        .....
        #.#.#";

        let map_7 = "#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#";

        let map_8 = ".##..
        .##.#
        .....
        #.##.
        ..##.
";

        let map_9 = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";

        let map_10 = "#####
        #####
        #####
        #####
        #####";

        let map_11 = "#...#
        .....
        .....
        .....
        #...#";

        let map_12 = ".#...
        ....#
        .....
        #....
        ...#.";

        let map_13 = "..#..
        .....
        #...#
        .....
        ..#..";

        let map_14 = "....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....";

        let map_15 = "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#";

        let map_16 = "..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..";

        let map_17 = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        let map_18 = "#######
        #######
        #######
        #######
        #######
        #######
        #######";

        let map_1 = parse_input(map_1);
        let map_2 = parse_input(map_2);
        let map_3 = parse_input(map_3);
        let map_4 = parse_input(map_4);
        let map_5 = parse_input(map_5);
        let map_6 = parse_input(map_6);
        let map_7 = parse_input(map_7);
        let map_8 = parse_input(map_8);
        let map_9 = parse_input(map_9);
        let map_10 = parse_input(map_10);
        let map_11 = parse_input(map_11);
        let map_12 = parse_input(map_12);
        let map_13 = parse_input(map_13);
        let map_14 = parse_input(map_14);
        let map_15 = parse_input(map_15);
        let map_16 = parse_input(map_16);
        let map_17 = parse_input(map_17);
        let map_18 = parse_input(map_18);

        assert_eq!(
            map_9,
            Map(vec![
                vec!['#', '.', '#', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '#', '.', '#'],
                vec!['.', '.', '.', '.', '.'],
                vec!['#', '.', '#', '.', '#']
            ])
        );

        assert_eq!(map_9.value(0, 0), '#');
        assert_eq!(map_8.value(0, 3), '#');
        assert_eq!(map_2.value(1, 3), '#');

        assert_eq!(part_01(&map_1), 1);
        assert_eq!(part_01(&map_2), 1);
        assert_eq!(part_01(&map_3), 1);
        assert_eq!(part_01(&map_4), 1);
        assert_eq!(part_01(&map_5), 2);
        assert_eq!(part_01(&map_6), 2);
        assert_eq!(part_01(&map_7), 2);
        assert_eq!(part_01(&map_8), 2);
        assert_eq!(part_01(&map_9), 5);
        assert_eq!(part_01(&map_10), 30);

        assert_eq!(part_02(&map_11), 1);
        assert_eq!(part_02(&map_12), 1);
        assert_eq!(part_02(&map_13), 1);
        assert_eq!(part_02(&map_14), 1);
        assert_eq!(part_02(&map_15), 6);
        assert_eq!(part_02(&map_16), 6);
        assert_eq!(part_02(&map_17), 5);
        assert_eq!(part_02(&map_18), 196);
    }
}
