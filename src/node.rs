use crate::Directions;

pub struct Node<P: Copy, D: Directions> {
    pub position: P,
    pub cost: usize,
    pub back: D,
}

impl<P: Copy, D: Directions> Node<P, D> {
    pub fn new(position: P, cost: usize, back: D) -> Self {
        Self { position, cost, back }
    }
}

impl<P: Copy + PartialEq, D: Directions> PartialEq for Node<P, D> {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.position == other.position
    }
}

impl<P: Copy + PartialEq, D: Directions> Eq for Node<P, D> {}

impl<P: Copy + Ord, D: Directions> PartialOrd for Node<P, D> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<P: Copy + Ord, D: Directions> Ord for Node<P, D> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost).then_with(|| other.position.cmp(&self.position))
    }
}
