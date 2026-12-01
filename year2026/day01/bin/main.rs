use std::{collections::HashMap, fs};

fn main() {
    v1();
    v2();
}

fn v1() {
    let data = fs::read_to_string("year2026/day01/data.txt").unwrap();

    let ids = data
        .split_ascii_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect::<Vec<_>>();

    let mut map = HashMap::new();

    for id in ids {
        map.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut pairs = Vec::new();
    for (id, count) in map {
        pairs.push((id, count));
    }

    pairs.sort_by(|(_, count_1), (_, count_2)| count_1.cmp(count_2));
    pairs.reverse();

    let v1 = pairs[0].0;
    let v2 = pairs[1].0;
    let v3 = pairs[2].0;

    println!("V1: {}", v1 * v2 * v3);
}

fn v2() {
    let data = fs::read_to_string("year2026/day01/data.txt").unwrap();

    let ids = data
        .split_ascii_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect::<Vec<_>>();

    let mut map = HashMap::new();

    for id in ids {
        map.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut pairs = Vec::new();
    for (id, count) in map {
        pairs.push((id, count));
    }

    pairs.sort_by(|(_, count_1), (_, count_2)| count_1.cmp(count_2));

    let v1 = pairs[0].0;
    let v2 = pairs[1].0;
    let v3 = pairs[2].0;

    println!("V2: {}", v1 * v2 * v3);
}
