pub fn day3_1(input: &str) -> usize {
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
            (index, width);
            [
                input[index],                          //links oben
                input[index + width],                  //rechts oben
                input[index + line_len * width],       //links unten
                input[index + (line_len + 1) * width], // rechts unten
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
