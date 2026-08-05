use std::fmt::Debug;

pub trait Directions: Copy + Iterator<Item = Self> + Debug + Default {
    fn is_empty(self) -> bool;

    fn is_cardinal(self) -> bool;
    
    fn len(self) -> u32;
    
    #[must_use]
    fn unset(self, direction: Self) -> Self;

    #[must_use]
    fn opposite(self) -> Self;

    #[must_use]
    fn random(self, random: u64) -> Self;
}
