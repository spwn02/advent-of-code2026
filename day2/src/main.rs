use itertools::Itertools;

fn part_one() {
    let mut distance = 0usize;

    let mut waypoints = ['r', 'o', 'y', 'g', 'b', 'v'].iter().cycle();
    _ = waypoints.next();

    let input = include_str!("./input.txt");

    for x in input.chars().filter(|x| !x.is_whitespace()) {
        let mut next = waypoints.next().unwrap();
        distance += 1;

        while x.ne(next) {
            next = waypoints.next().unwrap();
            distance += 1;
        }
    }
    println!("{distance}");
}

fn part_two() {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let lookup = ['r', 'v', 'b', 'g', 'y', 'o'];

    let input = include_str!("./input.txt");

    let rearranged = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| (c, lookup.iter().position(|x| &c == x).unwrap()))
        .sorted_by(|prev, next| prev.1.cmp(&next.1))
        .map(|(c, _)| c)
        .collect::<String>();

    let mut distance = 0;

    let calculate_distance = |prev: char, next: char| -> usize {
        if prev == next {
            return 6;
        }

        let prev_pos = waypoints.iter().position(|c| c == &prev).unwrap();
        let next_pos = waypoints.iter().position(|c| c == &next).unwrap();
        let mut diff = (next_pos as isize) - (prev_pos as isize);

        if diff < 0 {
            diff += 6
        }

        diff as usize
    };

    if let Some(c) = rearranged.chars().next() {
        distance += calculate_distance('r', c);
    }

    rearranged
        .chars()
        .tuple_windows::<(char, char)>()
        .for_each(|(prev, next)| {
            distance += calculate_distance(prev, next);
        });

    println!("{distance}");
}

fn main() {
    part_one();
    part_two();
}
