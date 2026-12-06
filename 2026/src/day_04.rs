use std::fmt::{Debug, Formatter};
use std::fs::read_to_string;

#[derive(Clone, PartialEq)]
enum BarcodeLetter {
    Letter(u64),
    Slot(Option<u64>),
}

impl Debug for BarcodeLetter {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BarcodeLetter::Letter(c) => write!(f, "{}", *c as u8 as char),
            BarcodeLetter::Slot(_) => write!(f, "?"),
        }
    }
}

type DamagedBarcode = Vec<BarcodeLetter>;

fn parse_input(input_type: InputType) -> Vec<DamagedBarcode> {
    let input_string = match input_type {
        InputType::FilePath(path) => read_to_string(path).unwrap(),
        InputType::Raw(input_string) => input_string,
    };

    input_string
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '?' => BarcodeLetter::Slot(None),
                    c => BarcodeLetter::Letter(c as u64),
                })
                .collect::<Vec<_>>()
        })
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
fn pattern_matches(pattern: &[BarcodeLetter], candidate: &[BarcodeLetter]) -> bool {
    let all_match = pattern.iter().zip(candidate).all(|(p, c)| match (p, c) {
        (BarcodeLetter::Letter(p), BarcodeLetter::Letter(c)) => *p == *c,
        (_, _) => true,
    });

    pattern.len() == candidate.len() && all_match
}

fn calc_barcode_min_cost(barcode: &DamagedBarcode) -> u64 {
    let mut slice_len = 1;

    'outer: loop {
        let chunks = barcode
            .chunks(slice_len)
            .map(|chunk| {
                let mut v = chunk.to_vec();
                v.resize(slice_len, BarcodeLetter::Slot(None));
                v
            })
            .collect::<Vec<_>>();

        for i in 0..chunks.len() {
            for j in i..chunks.len() {
                let lhs = &chunks[i];
                let rhs = &chunks[j];

                // println!("{:?} \t =?= \t {:?}", lhs, rhs);
                if !pattern_matches(lhs, rhs) {
                    slice_len += 1;
                    continue 'outer;
                }
            }
        }

        break;
    }

    slice_len as u64
}

// rgbrgbrgbr -> rgb
// ?rv-> rv
// o??v???y -> ovyvo
// ??bg?v?? -> bvbg
// ??b????? -> b
#[allow(unused_mut, unused_variables)]
fn calc_barcode_min_cost_unfinished(barcode: &DamagedBarcode) -> u64 {
    let mut slice_len = 1;
    let mut slice_pos = 0;
    let mut current_index = 0;

    for new_letter in barcode.iter().skip(1) {
        match new_letter {
            BarcodeLetter::Slot(_) => continue,
            BarcodeLetter::Letter(new_letter_c) => {
                match barcode[slice_pos] {
                    BarcodeLetter::Letter(slice_c) => {
                        if slice_c == *new_letter_c {
                            // all good
                        } else {
                            // handle
                        }
                    }
                    BarcodeLetter::Slot(mut slice_slot) => {
                        match slice_slot {
                            Some(slice_slot_c) => {
                                if slice_slot_c == *new_letter_c {
                                    // all good
                                } else {
                                    // expand state
                                }
                            }
                            None => {
                                // load the new letter to the slot
                                slice_slot.replace(*new_letter_c);
                            }
                        }
                    }
                }
            }
        }
    }

    slice_len
}

fn solve_part_2(input_type: InputType) -> u64 {
    let input = parse_input(input_type);

    let long_barcode: DamagedBarcode = input.into_iter().flatten().collect();

    calc_barcode_min_cost(&long_barcode)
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
        assert_eq!(answer, 16);
    }

    #[test]
    fn part_1() {
        let input = InputType::FilePath("./inputs/input_04.txt".to_string());
        let answer = solve_part_1(input);
        assert_eq!(answer, 7928);
    }

    #[test]
    fn part_2_example() {
        let input = InputType::Raw(
            "\
rro??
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
?r??v?r"
                .to_string(),
        );
        let answer = solve_part_2(input);
        assert_eq!(answer, 16);
    }

    #[test]
    fn part_2() {
        let input = InputType::FilePath("./inputs/input_04.txt".to_string());
        let answer = solve_part_2(input);
        assert_eq!(answer, 1844);
    }
}
