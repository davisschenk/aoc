fn load_file(input: &str) -> Vec<u8> {
    input.split(",").map(|f| f.parse().unwrap()).collect()
}

fn simulate_fishes(fishes: Vec<u8>, days: usize) -> [usize; 9] {
    let mut better_fishes = [0usize; 9];
    for fish in fishes {
        better_fishes[fish as usize] += 1;
    }

    for _day in 0..days {
        better_fishes.rotate_left(1);
        better_fishes[6] += better_fishes[8];
    }

    better_fishes
}

fn part_one(input: &str) -> usize {
    let fishes = load_file(input);

    let fishes = simulate_fishes(fishes, 80);

    fishes.iter().sum()
}

fn part_two(input: &str) -> usize {
    let fishes = load_file(input);

    let fishes = simulate_fishes(fishes, 256);

    fishes.iter().sum()
}

aoc_utils::aoc_problem!(day_06, part_one, 380612, part_two, 1710166656900);
