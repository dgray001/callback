use crate::piece::{ActivePiece, Cell};

pub const COLUMNS: usize = 10;
pub const ROWS: usize = 20;
pub const EMPTY: u8 = 0;
pub const GHOST: u8 = 8;

type Row = [u8; COLUMNS];

pub struct Board {
    rows: [Row; ROWS],
}

impl Board {
    pub fn new() -> Self {
        Self {
            rows: [[EMPTY; COLUMNS]; ROWS],
        }
    }

    pub fn fits(&self, piece: ActivePiece) -> bool {
        piece.cells().iter().all(|&cell| {
            board_index(cell).is_some_and(|(row, column)| self.rows[row][column] == EMPTY)
        })
    }

    pub fn lock(&mut self, piece: ActivePiece) {
        for (row, column) in piece.cells().into_iter().filter_map(board_index) {
            self.rows[row][column] = piece.kind.color_index();
        }
    }

    pub fn clear_full_rows(&mut self) -> u32 {
        let remaining: Vec<Row> = self
            .rows
            .iter()
            .filter(|row| row.contains(&EMPTY))
            .copied()
            .collect();
        let cleared: usize = ROWS - remaining.len();
        let mut rows: [Row; ROWS] = [[EMPTY; COLUMNS]; ROWS];
        rows[cleared..].copy_from_slice(&remaining);
        self.rows = rows;
        u32::try_from(cleared).unwrap_or(0)
    }

    pub fn cells_with(&self, piece: Option<ActivePiece>, ghost: Option<ActivePiece>) -> Vec<u8> {
        let mut rows: [Row; ROWS] = self.rows;
        let overlays: [Option<(ActivePiece, u8)>; 2] = [
            ghost.map(|ghost: ActivePiece| (ghost, GHOST)),
            piece.map(|piece: ActivePiece| (piece, piece.kind.color_index())),
        ];
        for (overlay, value) in overlays.into_iter().flatten() {
            for (row, column) in overlay.cells().into_iter().filter_map(board_index) {
                rows[row][column] = value;
            }
        }
        rows.concat()
    }
}

fn board_index((row, column): Cell) -> Option<(usize, usize)> {
    let row: usize = usize::try_from(row).ok().filter(|&row| row < ROWS)?;
    let column: usize = usize::try_from(column)
        .ok()
        .filter(|&column| column < COLUMNS)?;
    Some((row, column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::Tetromino;

    #[test]
    fn full_rows_clear_and_rows_above_fall() {
        let mut board: Board = Board::new();
        board.rows[ROWS - 1] = [1; COLUMNS];
        board.rows[ROWS - 2][0] = 3;
        assert_eq!(board.clear_full_rows(), 1);
        assert_eq!(board.rows[ROWS - 1][0], 3);
        assert!(board.rows[ROWS - 2].iter().all(|&cell| cell == EMPTY));
    }

    #[test]
    fn pieces_outside_the_board_do_not_fit() {
        let board: Board = Board::new();
        let piece: ActivePiece = ActivePiece::spawn(Tetromino::I, 4);
        assert!(board.fits(piece));
        assert!(!board.fits(piece.shifted(0, -4)));
        assert!(!board.fits(piece.shifted(i8::try_from(ROWS).unwrap_or(i8::MAX), 0)));
    }
}
