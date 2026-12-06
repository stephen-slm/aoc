// Day 4: Perilous Pier
// Each line is a barcode; ? represents an unknown colour. Find the shortest
// repeating instructions for each barcode and sum their lengths.

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let _barcodes = input::parse(input);

        // TODO: Implement Part 1.
        Solution {
            part1: String::new(),
            part2: String::new(),
        }
    }

    fn year(&self) -> i32 {
        2016
    }

    fn day(&self) -> i32 {
        4
    }

    fn example(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_instructions(barcodes: &[&str], expected: u32) {
        let result = Challenge {}.solve(barcodes.to_vec());
        assert_eq!(result.part1, expected.to_string(), "barcodes: {barcodes:?}");
    }

    #[test]
    fn repeating_rgb_requires_three_instructions() {
        assert_instructions(&["rgbrgbrgbr"], 3);
    }

    #[test]
    fn unknown_first_colour_requires_two_instructions() {
        assert_instructions(&["?rv"], 2);
    }

    #[test]
    fn separated_known_colours_require_five_instructions() {
        assert_instructions(&["o??v???y"], 5);
    }

    #[test]
    fn partially_damaged_barcode_requires_four_instructions() {
        assert_instructions(&["??bg?v??"], 4);
    }

    #[test]
    fn single_known_colour_requires_one_instruction() {
        assert_instructions(&["??b?????"], 1);
    }

    #[test]
    fn fully_illegible_barcode_requires_one_instruction() {
        assert_instructions(&["???"], 1);
    }

    #[test]
    fn complete_example_requires_sixteen_instructions() {
        let example = include_str!("../../../inputs/day4.example.txt");
        assert_instructions(&example.lines().collect::<Vec<_>>(), 16);
    }
}
