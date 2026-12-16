pub mod Day3;
pub mod day4;
pub mod day5;

use std::collections::HashMap;
use std::fs;

fn main() {
    println!("Hello, world!");
    //day1_1();
    //day2_1(&*fs::read_to_string("./src/Day2_1.txt").unwrap());
    //day2_2(&*fs::read_to_string("./src/Day2_1.txt").unwrap());
    //println!("{}",Day3::day3_1(&*fs::read_to_string("./src/Day3.txt").unwrap()));
    //println!("{}",Day3::day3_2(&*fs::read_to_string("./src/Day3.txt").unwrap()));
    //println!("{}", day4::day4_1(&*fs::read_to_string("./src/Day4.txt").unwrap()));
    //println!("{}", day4::day4_1(&*fs::read_to_string("./src/Day4.txt").unwrap().replace('\n', "")));
    //println!("{}", day5::day5_1(&*fs::read_to_string("./src/Day5.txt").unwrap()));
    //println!("{}", day5::day5_1("[9] [*9] [/2] [1->9] [oct] [bksp]"));
    println!("{}", day5::day5_2(&*fs::read_to_string("./src/Day5.txt").unwrap()));
    println!("{}", day5::day5_2("[9] [*9] [/2] [1->9] [oct] [bksp]"));
}
fn day1_1() {
    let input_file = fs::read_to_string("./src/Day1.txt");
    let input: Vec<i32> = input_file
        .unwrap()
        .lines()
        .map(|x| x.parse().unwrap())
        .collect();
    let mut dict = HashMap::<i32, i32>::new();
    println!("Loop");
    for i in input {
        dict.entry(i).and_modify(|count| *count += 1).or_insert(1);
    }
    let mut big = [1000; 3];
    let mut big_id = [1000; 3];
    for entry in dict {
        if entry.1 < big[0] {
            big[2] = big[1];
            big[1] = big[0];
            big[0] = entry.1;
            big_id[2] = big_id[1];
            big_id[1] = big_id[0];
            big_id[0] = entry.0;
        } else if entry.1 < big[1] {
            big[2] = big[1];
            big[1] = entry.1;
            big_id[2] = big_id[1];
            big_id[1] = entry.0;
        } else if entry.1 < big[2] {
            big[2] = entry.1;
            big_id[2] = entry.0;
        }
    }
    println!("{:?}", big_id[0] * big_id[1] * big_id[2]);
}

fn day2_2(input: &str) {
    let mut counts = [0; 6];
    for c in input.chars() {
        match c {
            'r' => counts[0] += 1,
            'v' => counts[1] += 1,
            'b' => counts[2] += 1,
            'g' => counts[3] += 1,
            'y' => counts[4] += 1,
            'o' => counts[5] += 1,
            _ => panic!(),
        }
    }
    let dif = 1;
    let mut result = 1;
    for i in counts {
        result += i * 6 - dif;
    }
    println!("{}", result);
}

pub fn day2_1(input: &str) {
    let result: u32 = std::iter::chain(
        std::iter::once([b'r', input.as_bytes()[0]]),
        input.as_bytes().array_windows().copied(),
    )
    .map(|[waypoint, target]| distance(waypoint, target))
    .sum();
    println!("{}", result);
}

fn distance(waypoint: u8, target: u8) -> u32 {
    let distance = ((6 + index(target) - index(waypoint)) % 6).into();
    if distance == 0 {
        6
    } else {
        distance
    }
}

fn index(color: u8) -> u8 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}
