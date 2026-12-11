use helpers::ChallengeSolution;
use solutions::*;

mod solutions;

fn main() {
    let days: Vec<Box<dyn ChallengeSolution>> = vec![
        Box::new(day1::Challenge {}),
        Box::new(day2::Challenge {}),
        Box::new(day3::Challenge {}),
        Box::new(day4::Challenge {}),
        Box::new(day5::Challenge {}),
        Box::new(day6::Challenge {}),
    ];

    // selective
    // let challenge_number = 9 - 7;

    // solve(&days[days.len() - 1]);
    solve(&days[2]);
}

pub fn solve(challenge: &Box<dyn ChallengeSolution>) {
    let mut setup = helpers::setup(challenge.year(), challenge.day(), challenge.example());
    let lines = helpers::get_lines(&setup.input_file_path);
    setup.solution = challenge.solve(lines.iter().map(String::as_str).collect());
}
