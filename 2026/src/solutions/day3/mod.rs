// Day 3: Foggy Forest
// The map contains trees (#) and ground (.). Count grid-aligned squares
// with trees at all four corners.

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let _grid = input::parse(input);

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
        3
    }

    fn example(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_squares(map: &str, expected: u32) {
        let result = Challenge {}.solve(map.lines().collect());
        assert_eq!(result.part1, expected.to_string(), "map:\n{map}");
    }

    #[test]
    fn outer_corners_contain_one_square() {
        assert_squares("#...#\n.....\n.....\n.....\n#...#", 1);
    }

    #[test]
    fn offset_corners_contain_one_square() {
        assert_squares(".#..#\n.....\n.....\n.#..#\n.....", 1);
    }

    #[test]
    fn adjacent_trees_contain_one_square() {
        assert_squares(".....\n.....\n.##..\n.##..\n.....", 1);
    }

    #[test]
    fn scattered_trees_contain_one_square() {
        assert_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1);
    }

    #[test]
    fn nested_squares_contain_two_squares() {
        assert_squares("#..#\n.##.\n.##.\n#..#", 2);
    }

    #[test]
    fn shared_corner_contain_two_squares() {
        assert_squares("#...#\n.....\n..#.#\n.....\n#.#.#", 2);
    }

    #[test]
    fn rectangular_map_contains_two_squares() {
        assert_squares(
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            2,
        );
    }

    #[test]
    fn scattered_trees_contain_two_squares() {
        assert_squares(".##..\n.##.#\n.....\n#.##.\n..##.", 2);
    }

    #[test]
    fn spaced_grid_contains_five_squares() {
        assert_squares("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5);
    }

    #[test]
    fn full_grid_contains_thirty_squares() {
        assert_squares("#####\n#####\n#####\n#####\n#####", 30);
    }
}
