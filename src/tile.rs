use crate::Directions;
use std::fmt::Debug;

pub trait Tile: Copy + Debug {
    type Directions: Directions;

    fn is_empty(self) -> bool;

    fn has_solution(self) -> bool;

    fn has_all_paths(self) -> bool;

    fn paths(self) -> Self::Directions;

    fn walls(self) -> Self::Directions;

    #[must_use]
    fn add_paths(self, direction: Self::Directions) -> Self;

    #[must_use]
    fn add_solution(self, direction: Self::Directions) -> Self;
}
