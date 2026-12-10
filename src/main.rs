use std::collections::HashMap;
use std::fs;

fn main() {
    println!("Hello, world!");
    //day1_1();
    //day2_1(&*fs::read_to_string("./src/Day2_1.txt").unwrap());
    //day2_2(&*fs::read_to_string("./src/Day2_1.txt").unwrap());
    println!("{}",day3_1(&*fs::read_to_string("./src/Day3.txt").unwrap()));
    println!("{}",day3_2(&*fs::read_to_string("./src/Day3.txt").unwrap()));
}
fn day1_1() {
    let input_file = fs::read_to_string("./src/Day1.txt");
    let input: Vec<i32> = input_file.unwrap().lines().map(|x| x.parse().unwrap()).collect();
    let mut dict = HashMap::<i32, i32>::new();
    println!("Loop");
    for i in input {
        dict.entry(i).and_modify(|count|*count +=1).or_insert(1);

    }
    let mut big = [1000; 3];
    let mut big_id = [1000; 3];
    for entry in dict{
        if entry.1 < big[0]{
            big[2]  = big[1];
            big[1] = big[0];
            big[0] = entry.1;
            big_id[2]  = big_id[1];
            big_id[1] = big_id[0];
            big_id[0] = entry.0;
        }
        else if entry.1< big[1] {
            big[2]  = big[1];
            big[1] = entry.1;
            big_id[2]  = big_id[1];
            big_id[1] = entry.0;
        }
        else if entry.1 < big[2] {
            big[2]  = entry.1;
            big_id[2]  = entry.0;
        }
    }
    println!("{:?}", big_id[0]* big_id[1]* big_id[2]);
}


fn day2_2(input: &str){
    let mut counts = [0;6];
    for c in input.chars(){
        match c{
            'r' => counts[0] += 1,
            'v' => counts[1] += 1,
            'b' => counts[2] += 1,
            'g' => counts[3] += 1,
            'y' => counts[4] += 1,
            'o' => counts[5] += 1,
            _ => panic!()
        }
    }
    let  dif = 1;
    let mut result = 1;
    for i in counts{
        result += i*6-dif;
    }
    println!("{}",result);
}


pub fn day2_1(input: &str) {
    let result :u32 = std::iter::chain(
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

fn day3_1(input: &str) -> usize {
    let line_len = input.find('\n').unwrap();
    let input = input.replace('\n', "");
    let input = input.as_bytes();
    (0..input.len())
        .flat_map(|index| {
            let colum = (index % line_len);
            let row = (index / line_len);
            let max_width = line_len - colum;
            let max_height = line_len - row;
            (1..std::cmp::min(max_width, max_height)).map(move |width| (index, width))
        })
        .filter(|&(index, width)| {
            (index, width);[
                input[index], //links oben
                input[index + width ], //rechts oben
                input[index + line_len * width ], //links unten
                input[index + (line_len + 1) * width ], // rechts unten
            ]
                .iter()
                .all(|&char| char == b'#')
        })
        .count()
}

pub fn day3_2(input: &str) -> usize {
    let Some(line_len) = input.find('\n') else {
        return 0;
    };
    let input = input.as_bytes();
    two_dimensional_coords(line_len)
        .flat_map(|position| all_rotated_squares(position, line_len))
        .map(|square| square.corners().map(|corner| corner.to_index(line_len)))
        .filter(|corners| {
            corners
                .iter()
                .all(|&index| input.get(index).is_some_and(|&char| char == b'#'))
        })
        .count()
}
fn all_rotated_squares(position: Position, line_len: usize) -> impl Iterator<Item = Square> {
    (1..line_len)
        .flat_map(|len| (0..len).map(move |height| (len - height, height)))
        .filter(move |&(width, height)| {
            position.line + height < line_len
                && height <= position.column
                && position.column + width < line_len
        })
        .map(move |(width, height)| Square {
            position,
            width,
            height,
        })
}

fn two_dimensional_coords(line_len: usize) -> impl Iterator<Item = Position> {
    (0..line_len).flat_map(move |line| (0..line_len).map(move |column| Position { line, column }))
}

#[derive(Copy, Clone, Debug)]
struct Square {
    position: Position,
    width: usize,
    height: usize,
}

#[derive(Copy, Clone, Debug)]
struct Position {
    line: usize,
    column: usize,
}

impl Square {
    fn corners(self) -> [Position; 4] {
        let Square {
            position: Position { line, column },
            width,
            height,
        } = self;
        [
            Position { line, column },
            Position {
                line: line + height,
                column: column + width,
            },
            Position {
                line: line + width,
                column: column - height,
            },
            Position {
                line: line + height + width,
                column: column + width - height,
            },
        ]
    }
}

impl Position {
    fn to_index(self, line_len: usize) -> usize {
        self.line * (line_len + 1) + self.column
    }
}

