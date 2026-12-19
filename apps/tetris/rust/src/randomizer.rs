use crate::piece::Tetromino;

pub struct BagRandomizer {
    state: u64,
    bag: Vec<Tetromino>,
}

impl BagRandomizer {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed | 1,
            bag: Vec::with_capacity(Tetromino::ALL.len()),
        }
    }

    pub fn next_piece(&mut self) -> Tetromino {
        if self.bag.is_empty() {
            self.refill();
        }
        self.bag.pop().unwrap_or(Tetromino::I)
    }

    fn refill(&mut self) {
        self.bag.extend(Tetromino::ALL);
        for upper in (1..self.bag.len()).rev() {
            let swap_index: usize = self.next_index(upper + 1);
            self.bag.swap(upper, swap_index);
        }
    }

    fn next_index(&mut self, bound: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        usize::try_from(self.state % bound as u64).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bag_contains_each_tetromino_once() {
        let mut randomizer: BagRandomizer = BagRandomizer::new(42);
        for _ in 0..3 {
            let mut bag: Vec<u8> = (0..7)
                .map(|_| randomizer.next_piece().color_index())
                .collect();
            bag.sort_unstable();
            assert_eq!(bag, vec![1, 2, 3, 4, 5, 6, 7]);
        }
    }
}
