// Day 5: Rhythmic Factory
// Starting from 0, find the distinct numbers reachable with at most three
// button presses and sum them. Buttons: [A], [*A], [/A], [A->B], [oct], [bksp].

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let _buttons = input::parse(input);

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
        5
    }

    fn example(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_reachable_numbers_sum_to_4268() {
        let example = include_str!("../../../inputs/day5.example.txt");
        let result = Challenge {}.solve(example.lines().collect());

        assert_eq!(result.part1, "4268");
    }
}
