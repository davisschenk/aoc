fn part_one(input: &str) -> usize {
    input
        .split_whitespace()
        .map(|f| f.parse::<i16>().unwrap())
        .collect::<Vec<i16>>()
        .windows(2)
        .filter(|f| f[0] < f[1])
        .count()
}

fn part_two(input: &str) -> usize {
    input
        .split_whitespace()
        .map(|f| f.parse::<i16>().unwrap())
        .collect::<Vec<i16>>()
        .windows(4)
        .filter(|f| f[0] + f[1] + f[2] < f[1] + f[2] + f[3])
        .count()
}

aoc_utils::aoc_problem!(day_01, part_one, 1266, part_two, 1217);
