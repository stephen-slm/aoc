pub fn parse(lines: Vec<String>) -> Vec<i32> {
    lines
        .iter()
        .flat_map(|line| line.chars())
        .filter(|character| !character.is_whitespace())
        .map(|character| match character {
            '(' => 1,
            ')' => -1,
            _ => panic!("Unexpected character in Day 1 input: {character}"),
        })
        .collect()
}
