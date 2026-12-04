pub fn parse(lines: Vec<&str>) -> Vec<i32> {
    lines
        .iter()
        .map(|line| line.trim().parse::<i32>().expect("Expected an i32 ID"))
        .collect()
}
