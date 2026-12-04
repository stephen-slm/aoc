use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<String>) -> Solution {
        let steps = input::parse(input);
        let mut floor = 0;
        let mut first_basement = None;

        for (index, step) in steps.iter().enumerate() {
            floor += step;
            if floor == -1 && first_basement.is_none() {
                first_basement = Some(index + 1);
            }
        }

        Solution {
            part1: floor.to_string(),
            part2: first_basement
                .map(|position| position.to_string())
                .unwrap_or_default(),
        }
    }

    fn year(&self) -> i32 {
        2015
    }

    fn day(&self) -> i32 {
        1
    }

    fn example(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_floors_and_first_basement_position() {
        for (input, floor, basement) in [
            ("(())", "0", ""),
            ("(((()(", "4", ""),
            (")", "-1", "1"),
            ("()())", "-1", "5"),
            (")))", "-3", "1"),
        ] {
            let result = Challenge {}.solve(vec![input.to_string()]);
            assert_eq!(result.part1, floor, "{input}");
            assert_eq!(result.part2, basement, "{input}");
        }
    }
}
