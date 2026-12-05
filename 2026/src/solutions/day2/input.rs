pub fn parse(lines: Vec<&str>) -> Vec<char> {
    lines.iter().flat_map(|line| line.trim().chars()).collect()
}
