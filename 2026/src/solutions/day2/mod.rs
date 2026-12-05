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

const PROGRAM: [char; 5] = ['o', 'b', 'b', 'v', 'b'];

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl Challenge {
    fn solution(&self, program: &[char], input: Vec<&str>) -> Solution {
        let lines = input::parse(input);
        let mut distance: u32 = 1;

        eprintln!("input: {:?}", lines);
        eprintln!("program: {:?}", program);

        let mut current_input_position: usize = 0;
        let mut first = true;

        for &step in program {
            for (index, waypoint) in lines.iter().enumerate().skip(current_input_position) {
                if first && waypoint.eq(&step) {
                    first = false;
                    break;
                }

                distance = distance + 1;

                if waypoint.eq(&step) {
                    current_input_position = index;
                    break;
                }
            }
        }

        eprintln!("{:?}", distance);

        Solution {
            part1: "".to_string(),
            part2: "".to_string(),
        }
    }
}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        self.solution(&PROGRAM, input)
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

    #[test]
    fn simple() {
        for (input, floor, basement) in [(vec!["1", "1", "2", "2", "3", "3", "99"], "6", "594")] {
                    let result = Challenge {}.solve(input.clone());
                    assert_eq!(result.part1, floor, "{input:?}");
                    assert_eq!(result.part2, basement, "{input:?}");
                }
    }
}
