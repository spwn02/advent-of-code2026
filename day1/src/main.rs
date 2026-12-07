use itertools::Itertools;
use std::collections::HashMap;

fn part1() {
    let mut map = HashMap::<u32, u32>::new();

    let numbers = include_str!("./input.txt")
        .split('\n')
        .filter_map(|x| x.parse::<u32>().ok());

    numbers.for_each(|x| match map.get_mut(&x) {
        Some(v) => *v += 1,
        None => {
            map.insert(x, 1);
        }
    });

    std::println!(
        "{:#?}",
        map.iter()
            .sorted_by(|first, second| first.1.cmp(second.1))
            .rev()
            .take(3)
            .map(|(k, _)| *k)
            .product::<u32>()
    );
}

fn part2() {
    let mut map = HashMap::<u32, u32>::new();

    let numbers = include_str!("./input.txt")
        .split('\n')
        .filter_map(|x| x.parse::<u32>().ok());

    numbers.for_each(|x| match map.get_mut(&x) {
        Some(v) => *v += 1,
        None => {
            map.insert(x, 1);
        }
    });

    std::println!(
        "{:#?}",
        map.iter()
            .sorted_by(|first, second| first.1.cmp(second.1))
            .take(3)
            .map(|(k, _)| *k)
            .product::<u32>()
    );
}

fn main() {
    part1();
    part2();
}
