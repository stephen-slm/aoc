// Day 3: Foggy Forest
// The map contains trees (#) and ground (.). Count grid-aligned squares
// with trees at all four corners.

use std::collections::HashSet;

use helpers::{ChallengeSolution, Solution};

mod input;

pub(crate) struct Challenge {}

impl ChallengeSolution for Challenge {
    fn solve(&self, input: Vec<&str>) -> Solution {
        let grid = input::parse(input);

        let mut set: HashSet<(usize, usize)> = std::collections::HashSet::new();

        for (y, row) in grid.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                // first go and locate all of the tree positions, at this point
                // then we can go and perform the diagonal walks. Maybe via
                // a formula.
                if cell == &'#' {
                    set.insert((x, y));
                }
            }
        }

        // At this point we know the bounary, we can locate all those diagonal.
        // and then down. We can probably work this out but first just loop the
        // counter until we hit the bounary, count the steps and see if its X
        // up also to form the sqsuare.
        let mut total_sqaures = 0;
        let mut total_sqaures_part_two = 0;

        for (_i, (x, y)) in set.iter().enumerate() {
            let mut counter = 0;

            let mut next_x = x.clone();
            let mut next_y = y.clone();

            while next_y + 1 < grid.len() && next_x + 1 < grid[0].len() {
                counter += 1;

                next_x += 1;
                next_y += 1;

                // bottom-right corner
                // top counter
                // bottom-left counter
                if set.contains(&(next_x, next_y))
                    && set.contains(&(next_x, next_y - counter))
                    && set.contains(&(next_x - counter, next_y))
                {
                    total_sqaures += 1
                }
            }
        }

        // Part two: walk clockwise around each candidate square.
        for &(x, y) in &set {
            for &(x2, y2) in &set {
                // Start rightwards and downwards (or level) to count each square once.
                if x2 <= x || y2 < y {
                    continue;
                }

                let mut direction_x = x2 as isize - x as isize;
                let mut direction_y = y2 as isize - y as isize;
                let mut next_x = x as isize;
                let mut next_y = y as isize;
                let mut is_square = true;

                for _ in 0..4 {
                    next_x += direction_x;
                    next_y += direction_y;

                    if next_y < 0
                        || next_y >= grid.len() as isize
                        || next_x < 0
                        || next_x >= grid[0].len() as isize
                        || !set.contains(&(next_x as usize, next_y as usize))
                    {
                        is_square = false;
                        break;
                    }

                    // Rotate the edge clockwise; grid y increases downwards.
                    (direction_x, direction_y) = (-direction_y, direction_x);
                }

                if is_square {
                    total_sqaures_part_two += 1;
                }
            }
        }

        Solution {
            part1: total_sqaures.to_string(),
            part2: total_sqaures_part_two.to_string(),
        }
    }

    fn year(&self) -> i32 {
        2016
    }

    fn day(&self) -> i32 {
        3
    }

    fn example(&self) -> bool {
        false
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
    // # . . . #
    // . . . . .
    // . . . . .
    // . . . . .
    // # . . . #
    fn outer_corners_contain_one_square() {
        assert_squares("#...#\n.....\n.....\n.....\n#...#", 1);
    }

    #[test]
    // . # . . #
    // . . . . .
    // . . . . .
    // . # . . #
    // . . . . .
    fn offset_corners_contain_one_square() {
        assert_squares(".#..#\n.....\n.....\n.#..#\n.....", 1);
    }

    #[test]
    // . . . . .
    // . . . . .
    // . # # . .
    // . # # . .
    // . . . . .
    fn adjacent_trees_contain_one_square() {
        assert_squares(".....\n.....\n.##..\n.##..\n.....", 1);
    }

    #[test]
    // # . # # #
    // . # # . #
    // # # . # #
    // . # . # .
    // . # # . #
    fn scattered_trees_contain_one_square() {
        assert_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1);
    }

    #[test]
    // # . . #
    // . # # .
    // . # # .
    // # . . #
    fn nested_squares_contain_two_squares() {
        assert_squares("#..#\n.##.\n.##.\n#..#", 2);
    }

    #[test]
    // # . . . #
    // . . . . .
    // . . # . #
    // . . . . .
    // # . # . #
    fn shared_corner_contain_two_squares() {
        assert_squares("#...#\n.....\n..#.#\n.....\n#.#.#", 2);
    }

    #[test]
    // # . . . # . .
    // . . . . . . .
    // . . # . . . #
    // . . . . . . .
    // # . . . # . .
    // . . . . . . .
    // . . # . . . #
    fn rectangular_map_contains_two_squares() {
        assert_squares(
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            2,
        );
    }

    #[test]
    // . # # . .
    // . # # . #
    // . . . . .
    // # . # # .
    // . . # # .
    fn scattered_trees_contain_two_squares() {
        assert_squares(".##..\n.##.#\n.....\n#.##.\n..##.", 2);
    }

    #[test]
    // # . # . #
    // . . . . .
    // # . # . #
    // . . . . .
    // # . # . #
    fn spaced_grid_contains_five_squares() {
        assert_squares("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5);
    }

    #[test]
    // # # # # #
    // # # # # #
    // # # # # #
    // # # # # #
    // # # # # #
    fn full_grid_contains_thirty_squares() {
        assert_squares("#####\n#####\n#####\n#####\n#####", 30);
    }

    fn assert_part_two_squares(map: &str, expected: u32) {
        let result = Challenge {}.solve(map.lines().collect());
        assert_eq!(result.part2, expected.to_string(), "map:\n{map}");
    }

    #[test]
    // # . . . #
    // . . . . .
    // . . . . .
    // . . . . .
    // # . . . #
    fn part_two_outer_corners_contain_one_square() {
        assert_part_two_squares("#...#\n.....\n.....\n.....\n#...#", 1);
    }

    #[test]
    // . # . . .
    // . . . . #
    // . . . . .
    // # . . . .
    // . . . # .
    fn part_two_rotated_corners_contain_one_square() {
        assert_part_two_squares(".#...\n....#\n.....\n#....\n...#.", 1);
    }

    #[test]
    // . . # . .
    // . . . . .
    // # . . . #
    // . . . . .
    // . . # . .
    fn part_two_diamond_contains_one_square() {
        assert_part_two_squares("..#..\n.....\n#...#\n.....\n..#..", 1);
    }

    #[test]
    // . . . . # . .
    // . . . . . . .
    // # . . . . . .
    // . . . . . . .
    // . . . . . . #
    // . . . . . . .
    // . . # . . . .
    fn part_two_large_rotated_corners_contain_one_square() {
        assert_part_two_squares(
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            1,
        );
    }

    #[test]
    // # . . # . . #
    // . . . . . . .
    // . . . . . . .
    // # . . # . . #
    // . . . . . . .
    // . . . . . . .
    // # . . # . . #
    fn part_two_spaced_grid_contains_six_squares() {
        assert_part_two_squares(
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            6,
        );
    }

    #[test]
    // . . # . . . .
    // . . . . # . .
    // . # . . . . #
    // . . . # . . .
    // # . . . . # .
    // . . # . . . .
    // . . . . # . .
    fn part_two_rotated_grid_contains_six_squares() {
        assert_part_two_squares(
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            6,
        );
    }

    #[test]
    // # . # # #
    // . # # . #
    // # # . # #
    // . # . # .
    // . # # . #
    fn part_two_scattered_trees_contain_five_squares() {
        assert_part_two_squares("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5);
    }

    #[test]
    // # # # # # # #
    // # # # # # # #
    // # # # # # # #
    // # # # # # # #
    // # # # # # # #
    // # # # # # # #
    // # # # # # # #
    fn part_two_full_grid_contains_196_squares() {
        assert_part_two_squares(
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            196,
        );
    }
}
