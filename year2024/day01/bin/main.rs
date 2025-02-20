use std::fs;

fn v1() {
    let data = fs::read_to_string("year2024/day01/data.txt").unwrap();

    let mut l1 = Vec::new();
    let mut l2 = Vec::new();

    for line in data.lines() {
        let numbers: Vec<&str> = line.split_ascii_whitespace().collect();
        l1.push(numbers[0].parse::<i32>().unwrap());
        l2.push(numbers[1].parse::<i32>().unwrap());
    }

    l1.sort();
    l2.sort();

    let mut sum = 0;
    for (n1, n2) in l1.iter().zip(l2.iter()) {
        let diff = (n1 - n2).abs();
        sum += diff;
    }

    println!("Result: {sum}");
}

fn v2() {
    let data = fs::read_to_string("year2024/day01/data.txt").unwrap();

    let mut l1 = Vec::new();
    let mut l2 = Vec::new();

    for line in data.lines() {
        let numbers: Vec<&str> = line.split_ascii_whitespace().collect();
        l1.push(numbers[0].parse::<i32>().unwrap());
        l2.push(numbers[1].parse::<i32>().unwrap());
    }

    let mut  sum = 0;
    for n1 in l1 {
        let appearance = l2.iter().filter(|n2| n1 == **n2).count() as i32;
        sum += n1 * appearance;
    }

    println!("Result: {sum}");
}

fn main() {
    v1();
    v2();
}