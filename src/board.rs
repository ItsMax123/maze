use crate::{Directions, Node, SplitMix, Tile};
use std::collections::BinaryHeap;
use std::fmt::Debug;

pub trait Board: Sized {
    type Position: Copy + Ord + Debug;
    type Directions: Directions;
    type Tile: Tile<Directions = Self::Directions>;

    const AREA: usize;

    fn start(&self) -> Self::Position;

    fn end(&self) -> Self::Position;

    fn get(&self, position: Self::Position) -> Self::Tile;

    fn set(&mut self, position: Self::Position, tile: Self::Tile);

    fn offset(position: Self::Position, direction: Self::Directions, distance: usize) -> Option<Self::Position>;

    fn generate(&mut self, seed: u64) {
        let mut random = SplitMix::new(seed);
        let mut position = self.start();
        let mut tile = self.get(position);
        let mut tiles = Vec::new();
        let mut generated = 1;

        loop {
            loop {
                let mut available_directions: Self::Directions = tile.walls();
                for neighbour_direction in available_directions {
                    if let Some(neighbour_position) = Self::offset(position, neighbour_direction, 1) {
                        if self.get(neighbour_position).is_empty() {
                            continue;
                        }
                    }
                    available_directions = available_directions.unset(neighbour_direction);
                }

                if available_directions.is_empty() {
                    break;
                }

                let direction = {
                    if available_directions.is_cardinal() {
                        available_directions
                    } else {
                        tiles.push(position);
                        available_directions.random(random.next())
                    }
                };

                self.set(position, tile.add_paths(direction));
                position = Self::offset(position, direction, 1).unwrap();
                tile = self.get(position).add_paths(direction.opposite());
                self.set(position, tile);

                generated += 1;
                if generated == Self::AREA {
                    return;
                }

                if position == self.end() {
                    break;
                }
            }

            loop {
                debug_assert!(!tiles.is_empty());

                let id = random.next() as usize % tiles.len();
                position = tiles[id];
                tiles.swap_remove(id);

                tile = self.get(position);
                if tile.has_all_paths() {
                    continue;
                }

                break;
            }
        }
    }

    fn solve(&mut self) {
        let mut nodes: BinaryHeap<Node<Self::Position, Self::Directions>> = BinaryHeap::new();
        nodes.push(Node::new(self.end(), 0, Self::Directions::default()));

        while !nodes.is_empty() {
            let node = nodes.pop().unwrap();

            let tile = self.get(node.position);
            if tile.has_solution() {
                continue;
            }

            self.set(node.position, tile.add_solution(node.back));
            if node.position == self.start() {
                break;
            }

            for mut direction in tile.paths().unset(node.back) {
                let mut cost = node.cost + 1;
                let mut position = node.position;

                loop {
                    debug_assert!(direction.is_cardinal());

                    match Self::offset(position, direction, 1) {
                        Some(p) => position = p,
                        None => break,
                    }

                    if position == self.start() {
                        nodes.push(Node::new(position, cost, direction.opposite()));
                        break;
                    }

                    let tile = self.get(position);
                    if tile.has_solution() {
                        break;
                    }

                    let paths = tile.paths();
                    match paths.len() {
                        0|1 => break,
                        2 => {
                            direction = paths.unset(direction.opposite());
                            cost += 1;
                        }
                        _ => {
                            nodes.push(Node::new(position, cost, direction.opposite()));
                            break;
                        }
                    }
                }
            }
        }
    }
}
