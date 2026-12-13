// Day 4: Perilous Pier
// Each line is a barcode; ? represents an unknown colour. Find the shortest
// repeating instructions for each barcode and sum their lengths.

use std::vec;

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

// Each line of text in the list represents a single barcode. Barcodes consist
// of an ordered list of any of six colors:
// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
//
// However, none of the barcodes are in good condition, and parts of the
// barcodes can't be read at all; whenever a color can't be determined, a
// question mark (?) is given instead.
impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let barcodes = input::parse(input);
        let mut total_groups = 0;

        // first, split each section into continous sections of `non?` and `?.
        // count the total number of each before we continue.
        //
        // Rules
        //
        // "??a??" - any single letter is a single group
        // "????" - any all ? can be a single group.
        // use only the existing characters to creat the minimum cost.

        for (_i, list) in barcodes.iter().enumerate() {
            let mut tracking_list: Vec<Vec<char>> = vec![];

            let mut next: Vec<char> = vec![];
            let mut last: Option<char> = None;

            let mut total_question_groups = 0;
            let mut total_word_groups = 0;

            for (_j, barcode_value) in list.iter().enumerate() {
                if last.is_some_and(|previous| (previous == '?') != (*barcode_value == '?')) {
                    tracking_list.push(std::mem::take(&mut next));
                }

                next.push(barcode_value.clone());
                last = Some(*barcode_value);
            }

            if next.len() != 0 {
                tracking_list.push(std::mem::take(&mut next));
            }

            // if size is only 1, find the most repeating groups from
            // left to right, ensuring to catch the overlapping case.
            // [rgb,rgb,rgb,r]gb -> 3 (r, g, b).
            if tracking_list.len() == 1 && tracking_list.first().unwrap().first() != Some(&'?') {
                // find most repeating groups
                continue;
            }

            for group in &tracking_list {
                if group.first() == Some(&'?') {
                    total_question_groups += 1;
                    continue;
                }
                if group.first() != Some(&'?') {
                    total_word_groups += 1;
                    continue;
                }
            }

            // If we have no words or just a single word, then its just going to
            // be a count of one..
            if total_word_groups <= 1 {
                total_groups += 1;
                continue;
            }

            total_groups += total_question_groups + total_word_groups;
        }

        // TODO: Implement Part 1.
        Solution {
            part1: total_groups.to_string(),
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
