// Day 6: Obscured Airfield
// The manual describes undirected connections between orthogonally adjacent
// lights in a square grid. Find the ID of the light at the centre.

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let _connections = input::parse(input);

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
        6
    }

    fn example(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_centre_light_is_six() {
        let example = include_str!("../../../inputs/day6.example.txt");
        let result = Challenge {}.solve(example.lines().collect());

        assert_eq!(result.part1, "6");
    }
}
