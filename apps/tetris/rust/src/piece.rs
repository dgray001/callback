pub type Cell = (i8, i8);

pub const PREVIEW_COLUMNS: usize = 4;
pub const PREVIEW_ROWS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tetromino {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Tetromino {
    pub const ALL: [Self; 7] = [
        Self::I,
        Self::O,
        Self::T,
        Self::S,
        Self::Z,
        Self::J,
        Self::L,
    ];

    pub fn color_index(self) -> u8 {
        self as u8 + 1
    }

    pub fn preview_cells(self) -> Vec<u8> {
        let cells: [Cell; 4] = self.spawn_cells();
        let top_row: i8 = cells.iter().map(|&(row, _)| row).min().unwrap_or(0);
        let mut grid: Vec<u8> = vec![0; PREVIEW_COLUMNS * PREVIEW_ROWS];
        for (row, column) in cells {
            let index: Option<usize> = usize::try_from(row - top_row)
                .ok()
                .zip(usize::try_from(column + 1).ok())
                .map(|(row, column)| row * PREVIEW_COLUMNS + column);
            if let Some(cell) = index.and_then(|index| grid.get_mut(index)) {
                *cell = self.color_index();
            }
        }
        grid
    }

    fn spawn_cells(self) -> [Cell; 4] {
        match self {
            Self::I => [(0, -1), (0, 0), (0, 1), (0, 2)],
            Self::O => [(0, 0), (0, 1), (1, 0), (1, 1)],
            Self::T => [(0, -1), (0, 0), (0, 1), (-1, 0)],
            Self::S => [(0, -1), (0, 0), (-1, 0), (-1, 1)],
            Self::Z => [(-1, -1), (-1, 0), (0, 0), (0, 1)],
            Self::J => [(-1, -1), (0, -1), (0, 0), (0, 1)],
            Self::L => [(0, -1), (0, 0), (0, 1), (-1, 1)],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivePiece {
    pub kind: Tetromino,
    pub quarter_turns: u8,
    pub row: i8,
    pub column: i8,
}

impl ActivePiece {
    pub fn spawn(kind: Tetromino, column: i8) -> Self {
        Self {
            kind,
            quarter_turns: 0,
            row: 1,
            column,
        }
    }

    pub fn cells(self) -> [Cell; 4] {
        self.kind.spawn_cells().map(|(row, column)| {
            let (rotated_row, rotated_column) = self.rotate_clockwise((row, column));
            (rotated_row + self.row, rotated_column + self.column)
        })
    }

    pub fn shifted(self, rows: i8, columns: i8) -> Self {
        Self {
            row: self.row + rows,
            column: self.column + columns,
            ..self
        }
    }

    pub fn rotated(self) -> Self {
        Self {
            quarter_turns: (self.quarter_turns + 1) % 4,
            ..self
        }
    }

    fn rotate_clockwise(self, cell: Cell) -> Cell {
        if self.kind == Tetromino::O {
            return cell;
        }
        (0..self.quarter_turns).fold(cell, |(row, column), _| (column, -row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_rotations_return_to_spawn_shape() {
        for kind in Tetromino::ALL {
            let piece: ActivePiece = ActivePiece::spawn(kind, 4);
            let full_turn: ActivePiece = piece.rotated().rotated().rotated().rotated();
            assert_eq!(piece.cells(), full_turn.cells());
        }
    }

    #[test]
    fn every_preview_shows_all_four_cells() {
        for kind in Tetromino::ALL {
            let preview: Vec<u8> = kind.preview_cells();
            assert_eq!(preview.len(), PREVIEW_COLUMNS * PREVIEW_ROWS);
            assert_eq!(preview.iter().filter(|&&cell| cell != 0).count(), 4);
            assert!(preview.contains(&kind.color_index()));
        }
    }

    #[test]
    fn o_piece_does_not_change_when_rotated() {
        let piece: ActivePiece = ActivePiece::spawn(Tetromino::O, 4);
        assert_eq!(piece.cells(), piece.rotated().cells());
    }
}
