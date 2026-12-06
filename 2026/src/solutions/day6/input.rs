pub fn parse(lines: Vec<&str>) -> Vec<(u32, Vec<u32>)> {
    lines
        .iter()
        .map(|line| {
            let (light, connections) = line
                .split_once('-')
                .expect("Expected a light ID followed by '-' and connected IDs");
            let light = light.trim().parse::<u32>().expect("Expected a light ID");
            let connections = connections
                .split(',')
                .map(|id| {
                    id.trim()
                        .parse::<u32>()
                        .expect("Expected a connected light ID")
                })
                .collect();

            (light, connections)
        })
        .collect()
}
