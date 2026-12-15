fn load_file(input: &str) -> Vec<usize> {
    input.split(",").map(|f| f.parse().unwrap()).collect()
}

fn part_one(input: &str) -> usize {
    let crabs = load_file(input);

    let max_crab = crabs.iter().max().unwrap();
    let min_crab = crabs.iter().min().unwrap();

    (*min_crab..*max_crab)
        .map(|index| {
            crabs
                .iter()
                .map(|c| (*c as isize - index as isize).abs())
                .sum::<isize>()
        })
        .min()
        .unwrap() as usize
}

fn part_two(input: &str) -> usize {
    let crabs = load_file(input);

    let max_crab = crabs.iter().max().unwrap();
    let min_crab = crabs.iter().min().unwrap();

    (*min_crab..*max_crab)
        .map(|index| {
            crabs
                .iter()
                .map(|c| {
                    let a = (*c as isize - index as isize).abs();
                    (a + 1) * a / 2
                })
                .sum::<isize>()
        })
        .min()
        .unwrap() as usize
}

aoc_utils::aoc_problem!(day_07, part_one, 336040, part_two, 94813675);
