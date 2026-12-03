use std::fs::read_to_string;

fn parse_input(input_string: &str) -> Vec<Vec<bool>> {
    input_string
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unreachable!("Invalid character in input"),
                })
                .collect()
        })
        .collect()
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> usize {
    let map_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    let map = parse_input(map_string.as_str());
    let mut counter = 0;

    for row in 0..map.len() - 1 {
        for col in 0..map.len() - 1 {
            counter += count_squares(&map, col, row);
        }
    }

    counter
}

fn count_squares(map: &Vec<Vec<bool>>, row: usize, col: usize) -> usize {
    let mut counter = 0;
    let max_width = map[0].len() - row;
    let max_length = map[0].len() - col;
    let sub_square_size = max_length.min(max_width);

    for size in 1..sub_square_size {
        let corner_1 = map[row][col];
        let corner_2 = map[row][col + size];
        let corner_3 = map[row + size][col];
        let corner_4 = map[row + size][col + size];

        if corner_1 && corner_2 && corner_3 && corner_4 {
            counter += 1;
        }
    }

    counter
}

fn solve_part_2(input_type: InputType) -> usize {
    let map_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    let map = parse_input(map_string.as_str());

    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example() {
        let input = InputType::Raw(
            "\
#...#
.....
.....
.....
#...#"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);

        let input = InputType::Raw(
            "\
.#..#
.....
.....
.#..#
....."
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);

        let input = InputType::Raw(
            "\
#.###
.##.#
##.##
.#.#.
.##.#"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);

        let input = InputType::Raw(
            "\
#..#
.##.
.##.
#..#"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 2);

        let input = InputType::Raw(
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 2);

        let input = InputType::Raw(
            "\
.##..
.##.#
.....
#.##.
..##."
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 2);

        let input = InputType::Raw(
            "\
#.#.#
.....
#.#.#
.....
#.#.#"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 5);

        let input = InputType::Raw(
            "\
#####
#####
#####
#####
#####"
                .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 30);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_03.txt".to_string());
        let answer = solve_part_1(input);

        assert_eq!(answer, 325);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw(
            "
#...#
.....
.....
.....
#...#"
                .to_string(),
        );
        let answer = solve_part_2(input);

        assert_eq!(answer, 0);
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_03.txt".to_string());
        let answer = solve_part_2(input);

        assert_eq!(answer, 0);
    }
}
