// rom a brief conversation, you learn that the robot's job is to follow a long
// series of colorful waypoints, automatically watering, fertilizing, and weeding
// as it travels. The Elves are trying to figure out how far the robot's current
// program will take it.
//
// The waypoints appear in a repeating pattern of six colors:
//
// red (r),
// orange (o),
// yellow (y),
// green (g),
// blue (b),
// violet (v).
//
// The robot starts at a red waypoint.
//
// The robot always goes to the very next waypoint of the indicated color.
//
// So, the program rybryb could be rearranged into rrbbyy, giving a total distance of 32.
// The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
const WAYPOINTS: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

use helpers::{ChallengeSolution, Solution};
use std::collections::HashMap;

mod input;

pub(crate) struct Challenge {}

impl Challenge {
    fn solution(&self, program: &[char], input: Vec<&str>) -> Solution {
        let lines = input::parse(input);
        let mut distance: u32 = 0;

        let mut current_input_position: usize = 0;

        let mut missing_characters: Vec<char> = vec![];

        for &step in program {
            if missing_characters.contains(&step) {
                continue;
            }

            let mut additional_distance: u32 = 0;

            for (index, waypoint) in lines
                .iter()
                .enumerate()
                .cycle()
                .skip(current_input_position + 1)
            {
                additional_distance = additional_distance + 1;

                if waypoint.eq(&step) {
                    current_input_position = index;
                    break;
                }

                // This means that we did not find that character and that
                // character will never repeat.
                if index == current_input_position {
                    additional_distance = 0;
                    missing_characters.push(step.clone());
                    break;
                }
            }

            distance = distance + additional_distance;
        }

        Solution {
            part1: distance.to_string(),
            part2: "".to_string(),
        }
    }
}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let program = input::parse(input);
        let mut counts: HashMap<char, usize> = HashMap::new();
        for &colour in &program {
            *counts.entry(colour).or_insert(0) += 1;
        }

        let rearranged_program: Vec<char> = ['r', 'v', 'b', 'g', 'y', 'o']
            .into_iter()
            .flat_map(|colour| {
                std::iter::repeat_n(colour, counts.get(&colour).copied().unwrap_or(0))
            })
            .collect();

        Solution {
            part1: self.solution(&program, vec![WAYPOINTS]).part1,
            part2: self.solution(&rearranged_program, vec![WAYPOINTS]).part1,
        }
    }

    fn year(&self) -> i32 {
        2016
    }

    fn day(&self) -> i32 {
        2
    }

    fn example(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_distance(program: &str, expected_distance: u32) {
        let result = Challenge {}.solve(vec![program]);

        assert_eq!(
            result.part1,
            expected_distance.to_string(),
            "program: {program}"
        );
    }

    #[test]
    fn forward_program_travels_11() {
        assert_distance("roygbv", 11);
    }

    #[test]
    fn reverse_program_travels_30() {
        assert_distance("vbgyor", 30);
    }

    #[test]
    fn repeated_violet_travels_35() {
        assert_distance("vvvvvv", 35);
    }

    #[test]
    fn missing_waypoint_does_not_loop_forever() {
        let result = Challenge {}.solve(vec!["ox"]);
        assert_eq!(result.part1, "1".to_string(),);
    }

    fn assert_part_two_distance(program: &str, expected_distance: u32) {
        let result = Challenge {}.solve(vec![program]);

        assert_eq!(
            result.part2,
            expected_distance.to_string(),
            "program: {program}"
        );
    }

    #[test]
    fn part_two_rybryb_travels_32() {
        assert_part_two_distance("rybryb", 32);
    }

    #[test]
    fn part_two_vrvbvg_travels_33() {
        assert_part_two_distance("vrvbvg", 33);
    }

    #[test]
    fn part_two_groovyyoyo_travels_55() {
        assert_part_two_distance("groovyyoyo", 55);
    }

    #[test]
    fn part_two_repeated_spectrum_travels_103() {
        assert_part_two_distance("roygbvroygbvroygbv", 103);
    }
}
