use std::fs::read_to_string;

type Barcode = Vec<u64>;

fn parse_input(input_type: InputType) -> Vec<Barcode> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    input_string
        .lines()
        .map(|line| line.chars().map(|c| c as u64).collect::<Vec<_>>())
        .collect()
}

enum InputType {
    FilePath(String),
    Raw(String),
}

fn solve_part_1(input_type: InputType) -> u64 {
    parse_input(input_type)
        .iter()
        .map(|b| calc_barcode_min_cost(b))
        .sum()
}

// rgbrgbrgbr -> rgb
// ?rv-> rv
// o??v???y -> ovyvo
// ??bg?v?? -> bvbg
// ??b????? -> b
fn calc_barcode_min_cost(barcode: &Barcode) -> u64 {
    for num in barcode {

    }
    todo!()
}

fn solve_part_2(input_type: InputType) -> usize {
    _ = parse_input(input_type);

    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_1_example() {
        let input = InputType::Raw(
            "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
            .to_string(),
        );
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_04.txt".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw("examples".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_04.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1);
    }
}
