use maze::{Board, Directions, Tile};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs();
    println!("Seed: {}", seed);

    let mut board: Board2D<20, 10> = Board2D::new((0, 0), (19, 9));

    board.generate(seed);
    println!("{}", board);

    board.solve();
    println!("{}", board);
}



type Position2D = (usize, usize);



#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Default)]
struct Tile2D(u8);

impl Tile2D {
    const PATHS: u8 =  0b00001111;
    const SOLUTION: u8 = 0b11110000;
}

impl Tile2D {
    pub fn solution(self) -> Directions2D {
        Directions2D(self.0 >> 4)
    }
}

impl Tile for Tile2D {
    type Directions = Directions2D;

    fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn has_solution(self) -> bool {
        self.0 & Self::SOLUTION != 0
    }

    fn has_all_paths(self) -> bool {
        self.0 & Self::PATHS == Self::PATHS
    }

    fn paths(self) -> Self::Directions {
        Directions2D(self.0 & Self::PATHS)
    }

    fn walls(self) -> Self::Directions {
        Directions2D(!self.0 & Self::PATHS)
    }

    fn add_paths(self, direction: Self::Directions) -> Self {
        Self(self.0 | direction.0)
    }

    fn add_solution(self, direction: Self::Directions) -> Self {
        Self(self.0 | direction.0 << 4)
    }
}

impl std::fmt::Display for Tile2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Paths: {:4} Solution: {:4}", self.paths(), self.solution())
    }
}



#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Default)]
struct Directions2D(u8);

impl Directions2D {
    pub const ALL: [Self; 4] = [Self::NORTH, Self::EAST, Self::SOUTH, Self::WEST];
    pub const NORTH: Self = Self(1 << 0);
    pub const SOUTH: Self = Self(1 << 1);
    pub const EAST: Self =  Self(1 << 2);
    pub const WEST: Self =  Self(1 << 3);

    fn has(self, direction: Self) -> bool {
        self.0 & direction.0 == direction.0
    }
}

impl Directions for Directions2D {
    fn len(self) -> u32 {
        self.0.count_ones()
    }

    fn unset(self, direction: Self) -> Self {
        Self(self.0 & !direction.0)
    }

    fn opposite(self) -> Self {
        Self(((self.0 & 0b0101) << 1) | ((self.0 & 0b1010) >> 1))
    }

    fn random(self, random: u64) -> Self {
        let mut directions = [Self::default(); 4];
        let mut length = 0;

        for direction in Self::ALL {
            if self.0 & direction.0 == direction.0 {
                directions[length] = direction;
                length += 1;
            }
        }

        directions[random as usize % length]
    }
}

impl std::fmt::Display for Directions2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        if self.has(Directions2D::NORTH) { s.push('↑'); }
        if self.has(Directions2D::SOUTH) { s.push('↓'); }
        if self.has(Directions2D::EAST)  { s.push('→'); }
        if self.has(Directions2D::WEST)  { s.push('←'); }

        f.pad(&s)
    }
}

impl Iterator for Directions2D {
    type Item = Self;

    fn next(&mut self) -> Option<Self> {
        let position = self.0.trailing_zeros();
        if position >= 4 {
            return None;
        }
        self.0 &= self.0 - 1;
        Some(Self(1 << position))
    }
}



struct Board2D<const WIDTH: usize, const HEIGHT: usize> {
    grid: [[Tile2D; HEIGHT]; WIDTH],
    start: Position2D,
    end: Position2D,
}

impl<const WIDTH: usize, const HEIGHT: usize> Board2D<WIDTH, HEIGHT> {
    pub fn new(start: Position2D, end: Position2D) -> Self {
        Self { grid: [[Tile2D::default(); HEIGHT]; WIDTH], start, end }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize> Board for Board2D<WIDTH, HEIGHT> {
    type Position = Position2D;
    type Directions = Directions2D;
    type Tile = Tile2D;

    const AREA: usize = WIDTH * HEIGHT;

    fn start(&self) -> Self::Position {
        self.start
    }

    fn end(&self) -> Self::Position {
        self.end
    }

    fn get(&self, position: Self::Position) -> Self::Tile {
        self.grid[position.0][position.1]
    }

    fn set(&mut self, position: Self::Position, tile: Self::Tile) {
        self.grid[position.0][position.1] = tile;
    }

    fn find(position: Self::Position, direction: Self::Directions, distance: usize) -> Option<Self::Position> {
        match direction {
            Directions2D::NORTH => {
                if position.1 < distance {
                    None
                } else {
                    Some((position.0, position.1 - distance))
                }
            }
            Directions2D::SOUTH => {
                if position.1.checked_add(distance)? >= HEIGHT {
                    None
                } else {
                    Some((position.0, position.1 + distance))
                }
            }
            Directions2D::EAST => {
                if position.0 >= WIDTH - distance {
                    None
                } else {
                    Some((position.0 + distance, position.1))
                }
            }
            Directions2D::WEST => {
                if position.0 < distance {
                    None
                } else {
                    Some((position.0 - distance, position.1))
                }
            }
            _ => unreachable!(),
        }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize> std::fmt::Display for Board2D<WIDTH, HEIGHT> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..HEIGHT {
            let mut lines: [String; 3] = [String::new(), String::new(), String::new()];
            for x in 0..WIDTH {
                let tile = self.get((x, y));

                if tile.is_empty() {
                    lines[0].push_str("■ ■ ■ ");
                    lines[1].push_str("■ ■ ■ ");
                    lines[2].push_str("■ ■ ■ ");
                    continue;
                }

                lines[0].push_str(if tile.paths().has(Directions2D::NORTH) {
                    "■ | ■ "
                } else {
                    "■ ■ ■ "
                });

                lines[1].push_str(if tile.paths().has(Directions2D::WEST) {
                    "- "
                } else {
                    "■ "
                });

                lines[1].push(match tile.solution() {
                    Directions2D::NORTH => '↑',
                    Directions2D::SOUTH => '↓',
                    Directions2D::EAST => '→',
                    Directions2D::WEST => '←',
                    _ => {
                        if self.start() == (x, y) {
                            'S'
                        } else if self.end() == (x, y) {
                            'E'
                        } else {
                            '·'
                        }
                    },
                });

                lines[1].push_str(if tile.paths().has(Directions2D::EAST) {
                    " - "
                } else {
                    " ■ "
                });

                lines[2].push_str(if tile.paths().has(Directions2D::SOUTH) {
                    "■ | ■ "
                } else {
                    "■ ■ ■ "
                });
            }
            writeln!(f, "{}", lines.join("\n"))?;
        }
        Ok(())
    }
}
