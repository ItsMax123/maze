use maze::{Board, Directions, Tile};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs();
    println!("Seed: {}", seed);

    let mut board: Board3D<32, 8, 1> = Board3D::new((0, 0, 0), (31, 7, 0));

    board.generate(seed);
    // println!("{}", board);

    board.solve();
    // println!("{}", board);
}



type Position3D = (usize, usize, usize);



#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Default)]
struct Tile3D(u16);

impl Tile3D {
    const PATHS: u16 =  0b000000111111;
    const SOLUTION: u16 = 0b111111000000;
}

impl Tile3D {
    fn solution(self) -> Directions3D {
        Directions3D(self.0 >> 6)
    }
}

impl Tile for Tile3D {
    type Directions = Directions3D;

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
        Directions3D(self.0 & Self::PATHS)
    }

    fn walls(self) -> Self::Directions {
        Directions3D(!self.0 & Self::PATHS)
    }

    fn add_paths(self, direction: Self::Directions) -> Self {
        Self(self.0 | direction.0)
    }

    fn add_solution(self, direction: Self::Directions) -> Self {
        Self(self.0 | direction.0 << 6)
    }
}

impl std::fmt::Display for Tile3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Paths: {:6} Solution: {:6}", self.paths(), self.solution())
    }
}



#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Default)]
struct Directions3D(u16);

impl Directions3D {
    pub const ALL: [Self; 6] = [Self::NORTH, Self::EAST, Self::SOUTH, Self::WEST, Self::UP, Self::DOWN];
    pub const NORTH: Self = Self(1 << 0);
    pub const SOUTH: Self = Self(1 << 1);
    pub const EAST: Self =  Self(1 << 2);
    pub const WEST: Self =  Self(1 << 3);
    pub const UP: Self =    Self(1 << 4);
    pub const DOWN: Self =  Self(1 << 5);

    fn has(self, direction: Self) -> bool {
        self.0 & direction.0 == direction.0
    }
}

impl Directions for Directions3D {
    fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn is_cardinal(self) -> bool {
        self.0.is_power_of_two()
    }

    fn len(self) -> u32 {
        self.0.count_ones()
    }

    fn unset(self, direction: Self) -> Self {
        Self(self.0 & !direction.0)
    }

    fn opposite(self) -> Self {
        Self(((self.0 & 0b010101) << 1) | ((self.0 & 0b101010) >> 1))
    }

    fn random(self, random: u64) -> Self {
        let mut directions = [Self::default(); 6];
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

impl std::fmt::Display for Directions3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        if self.has(Directions3D::NORTH) { s.push('↑'); }
        if self.has(Directions3D::SOUTH) { s.push('↓'); }
        if self.has(Directions3D::EAST)  { s.push('→'); }
        if self.has(Directions3D::WEST)  { s.push('←'); }
        if self.has(Directions3D::UP)    { s.push('U'); }
        if self.has(Directions3D::DOWN)  { s.push('D'); }

        f.pad(&s)
    }
}

impl Iterator for Directions3D {
    type Item = Self;

    fn next(&mut self) -> Option<Self> {
        let position = self.0.trailing_zeros();
        if position >= 6 {
            return None;
        }
        self.0 &= self.0 - 1;
        Some(Self(1 << position))
    }
}



struct Board3D<const WIDTH: usize, const HEIGHT: usize, const DEPTH: usize> {
    grid: [[[Tile3D; DEPTH]; HEIGHT]; WIDTH],
    start: Position3D,
    end: Position3D,
}

impl<const WIDTH: usize, const HEIGHT: usize, const DEPTH: usize> Board3D<WIDTH, HEIGHT, DEPTH> {
    pub fn new(start: Position3D, end: Position3D) -> Self {
        Self { grid: [[[Tile3D::default(); DEPTH]; HEIGHT]; WIDTH], start, end }
    }
}

impl<const WIDTH: usize, const HEIGHT: usize, const DEPTH: usize> Board for Board3D<WIDTH, HEIGHT, DEPTH> {
    type Position = Position3D;
    type Directions = Directions3D;
    type Tile = Tile3D;

    const AREA: usize = WIDTH * HEIGHT * DEPTH;

    fn start(&self) -> Self::Position {
        self.start
    }

    fn end(&self) -> Self::Position {
        self.end
    }

    fn get(&self, position: Self::Position) -> Self::Tile {
        self.grid[position.0][position.1][position.2]
    }

    fn set(&mut self, position: Self::Position, tile: Self::Tile) {
        self.grid[position.0][position.1][position.2] = tile;
    }

    fn offset(position: Self::Position, direction: Self::Directions, distance: usize) -> Option<Self::Position> {
        match direction {
            Directions3D::NORTH => {
                if position.1 < distance {
                    None
                } else {
                    Some((position.0, position.1 - distance, position.2))
                }
            }
            Directions3D::SOUTH => {
                if position.1.checked_add(distance)? >= HEIGHT {
                    None
                } else {
                    Some((position.0, position.1 + distance, position.2))
                }
            }
            Directions3D::EAST => {
                if position.0 >= WIDTH - distance {
                    None
                } else {
                    Some((position.0 + distance, position.1, position.2))
                }
            }
            Directions3D::WEST => {
                if position.0 < distance {
                    None
                } else {
                    Some((position.0 - distance, position.1, position.2))
                }
            }
            Directions3D::UP => {
                if position.2 >= DEPTH - distance {
                    None
                } else {
                    Some((position.0, position.1, position.2 + distance))
                }
            }
            Directions3D::DOWN => {
                if position.2 < distance {
                    None
                } else {
                    Some((position.0, position.1, position.2 - distance))
                }
            }
            _ => unreachable!(),
        }
    }
}
