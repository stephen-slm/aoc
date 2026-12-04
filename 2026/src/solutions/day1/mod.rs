use std::collections::HashMap;

use helpers::{ChallengeSolution, Solution};

mod input;

// Maybe there's a faster way to find what they're looking for: identify the
// three most common IDs in the list. What do you get if you multiply together
// the three IDs which appear most often
//
// part 2
// This time, you'll need to identify the three least common IDs in the list.
// In the example list above, the three least common IDs are 45, 78, and 55;
// these multiply together to produce 193050.
pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let steps = input::parse(input);

        let mut count_list: HashMap<i32, i32> = HashMap::new();

        // Fixed-size array (type signature is superfluous).
        for (_index, step) in steps.iter().enumerate() {
            count_list
                .entry(step.clone())
                .and_modify(|m| *m += 1)
                .or_insert(1);
        }

        let mut count_vec: Vec<(&i32, &i32)> = count_list.iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));

        let first = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
        let last = count_vec[count_vec.len() - 1].0
            * count_vec[count_vec.len() - 2].0
            * count_vec[count_vec.len() - 3].0;

        Solution {
            part1: first.to_string(),
            part2: last.to_string(),
        }
    }

    fn year(&self) -> i32 {
        2016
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
    fn simple() {
        for (input, floor, basement) in [(vec!["1", "1", "2", "2", "3", "3", "99"], "6", "594")] {
            let result = Challenge {}.solve(input.clone());
            assert_eq!(result.part1, floor, "{input:?}");
            assert_eq!(result.part2, basement, "{input:?}");
        }
    }
}
