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

const PROGRAM: Array<char> = vec!['o', 'b', 'b', 'v', 'b'];

use std::vec;

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let lines = input::parse(input);
        let mut distance: u32 = 0;

        eprintln!("{:?}", lines);

        Solution {
            part1: "".to_string(),
            part2: "".to_string(),
        }
    }

    fn year(&self) -> i32 {
        2016
    }

    fn day(&self) -> i32 {
        2
    }

    fn example(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {}
}
