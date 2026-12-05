// rom a brief conversation, you learn that the robot's job is to follow a long
// series of colorful waypoints, automatically watering, fertilizing, and weeding
// as it travels. The Elves are trying to figure out how far the robot's current
// program will take it.
use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, _input: Vec<&str>) -> Solution {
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
