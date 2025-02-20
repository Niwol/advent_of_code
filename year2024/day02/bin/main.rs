use std::fs;

fn v1() {
    let data = fs::read_to_string("year2024/day02/data.txt").unwrap();

    let reports = data
        .lines()
        .map(|levels| {
            levels
                .split_ascii_whitespace()
                .map(|level| level.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut num_safe_reports = 0;

    for report in reports {
        if check_report(report) {
            num_safe_reports += 1;
        }
    }

    println!("Result: {num_safe_reports}");
}

fn v2() {
    let data = fs::read_to_string("year2024/day02/data.txt").unwrap();

    let reports = data
        .lines()
        .map(|levels| {
            levels
                .split_ascii_whitespace()
                .map(|level| level.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut num_safe_reports = 0;

    for report in reports {
        for i in 0..report.len() {
            let mut rep = report.clone();
            rep.remove(i);
            if check_report(rep) {
                num_safe_reports += 1;
                break;
            }
        }
    }

    println!("Result: {num_safe_reports}");
}

fn check_report(mut report: Vec<i32>) -> bool {
    if report[0] > report[1] {
        report.reverse();
    }

    for (i, entries) in report.windows(2).enumerate() {
        let diff = entries[1] - entries[0];
        if diff <= 0 || diff > 3 {
            return false;
        }
    }

    true
}

fn main() {
    v1();
    v2();
}
