use crate::board::{Board, COLUMNS, ROWS};
use crate::piece::{ActivePiece, PREVIEW_COLUMNS, PREVIEW_ROWS, Tetromino};
use crate::randomizer::BagRandomizer;

const SPAWN_COLUMN: i8 = 4;
const ROTATION_KICKS: [i8; 5] = [0, -1, 1, -2, 2];
const LINE_CLEAR_SCORES: [u32; 5] = [0, 100, 300, 500, 800];
const LINES_PER_LEVEL: u32 = 10;
const BASE_GRAVITY_MS: u32 = 800;
const GRAVITY_STEP_MS: u32 = 60;
const MIN_GRAVITY_MS: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TetrisInput {
    Left,
    Right,
    Rotate,
    SoftDrop,
    HardDrop,
    Restart,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CellGrid {
    pub columns: u8,
    pub rows: u8,
    pub cells: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TetrisSnapshot {
    pub board: CellGrid,
    pub next: CellGrid,
    pub score: u32,
    pub best_score: u32,
    pub lines: u32,
    pub level: u32,
    pub game_over: bool,
    pub gravity_interval_ms: u32,
}

pub struct Game {
    board: Board,
    randomizer: BagRandomizer,
    active: Option<ActivePiece>,
    next: Tetromino,
    score: u32,
    best_score: u32,
    lines: u32,
}

impl Game {
    pub fn new(seed: u64, best_score: u32) -> Self {
        let mut randomizer: BagRandomizer = BagRandomizer::new(seed);
        let mut game: Self = Self {
            board: Board::new(),
            next: randomizer.next_piece(),
            randomizer,
            active: None,
            score: 0,
            best_score,
            lines: 0,
        };
        game.spawn();
        game
    }

    pub fn apply(&mut self, input: TetrisInput) {
        match input {
            TetrisInput::Left => {
                self.try_transform(|piece| piece.shifted(0, -1));
            }
            TetrisInput::Right => {
                self.try_transform(|piece| piece.shifted(0, 1));
            }
            TetrisInput::Rotate => self.rotate(),
            TetrisInput::SoftDrop => self.tick(),
            TetrisInput::HardDrop => self.hard_drop(),
            TetrisInput::Restart => self.restart_if_over(),
        }
    }

    pub fn tick(&mut self) {
        if !self.try_transform(|piece| piece.shifted(1, 0)) {
            self.lock_active();
        }
    }

    pub fn snapshot(&self) -> TetrisSnapshot {
        TetrisSnapshot {
            board: cell_grid(
                COLUMNS,
                ROWS,
                self.board
                    .cells_with(self.active, self.active.map(|piece| self.landing(piece))),
            ),
            next: cell_grid(PREVIEW_COLUMNS, PREVIEW_ROWS, self.next.preview_cells()),
            score: self.score,
            best_score: self.best_score,
            lines: self.lines,
            level: self.level(),
            game_over: self.active.is_none(),
            gravity_interval_ms: BASE_GRAVITY_MS
                .saturating_sub(self.level() * GRAVITY_STEP_MS)
                .max(MIN_GRAVITY_MS),
        }
    }

    fn level(&self) -> u32 {
        self.lines / LINES_PER_LEVEL
    }

    fn try_transform(&mut self, transform: impl Fn(ActivePiece) -> ActivePiece) -> bool {
        let Some(candidate) = self.active.map(transform) else {
            return false;
        };
        let fits: bool = self.board.fits(candidate);
        if fits {
            self.active = Some(candidate);
        }
        fits
    }

    fn rotate(&mut self) {
        for kick in ROTATION_KICKS {
            if self.try_transform(|piece| piece.rotated().shifted(0, kick)) {
                return;
            }
        }
    }

    fn landing(&self, mut piece: ActivePiece) -> ActivePiece {
        while self.board.fits(piece.shifted(1, 0)) {
            piece = piece.shifted(1, 0);
        }
        piece
    }

    fn hard_drop(&mut self) {
        self.active = self.active.map(|piece| self.landing(piece));
        self.lock_active();
    }

    fn lock_active(&mut self) {
        let Some(active) = self.active.take() else {
            return;
        };
        self.board.lock(active);
        let cleared: u32 = self.board.clear_full_rows();
        let line_score: u32 = usize::try_from(cleared)
            .ok()
            .and_then(|index| LINE_CLEAR_SCORES.get(index).copied())
            .unwrap_or(0);
        self.score += line_score * (self.level() + 1);
        self.best_score = self.best_score.max(self.score);
        self.lines += cleared;
        self.spawn();
    }

    fn spawn(&mut self) {
        let kind: Tetromino = std::mem::replace(&mut self.next, self.randomizer.next_piece());
        let piece: ActivePiece = ActivePiece::spawn(kind, SPAWN_COLUMN);
        self.active = self.board.fits(piece).then_some(piece);
    }

    fn restart_if_over(&mut self) {
        if self.active.is_some() {
            return;
        }
        self.board = Board::new();
        self.score = 0;
        self.lines = 0;
        self.spawn();
    }
}

fn cell_grid(columns: usize, rows: usize, cells: Vec<u8>) -> CellGrid {
    CellGrid {
        columns: u8::try_from(columns).unwrap_or(u8::MAX),
        rows: u8::try_from(rows).unwrap_or(u8::MAX),
        cells,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{EMPTY, GHOST};

    fn filled_cells(game: &Game) -> usize {
        game.board
            .cells_with(None, None)
            .iter()
            .filter(|&&cell| cell != EMPTY)
            .count()
    }

    #[test]
    fn hard_drop_locks_piece_on_bottom_row() {
        let mut game: Game = Game::new(7, 0);
        game.apply(TetrisInput::HardDrop);
        let bottom_row: Vec<u8> =
            game.board.cells_with(None, None)[(ROWS - 1) * COLUMNS..].to_vec();
        assert!(bottom_row.iter().any(|&cell| cell != EMPTY));
        assert_eq!(filled_cells(&game), 4);
    }

    #[test]
    fn stacking_to_the_top_ends_the_game_and_restart_recovers() {
        let mut game: Game = Game::new(7, 0);
        while !game.snapshot().game_over {
            game.apply(TetrisInput::HardDrop);
        }
        game.apply(TetrisInput::Left);
        assert!(game.snapshot().game_over);
        game.apply(TetrisInput::Restart);
        assert!(!game.snapshot().game_over);
        assert_eq!(filled_cells(&game), 0);
    }

    #[test]
    fn restart_is_ignored_while_playing() {
        let mut game: Game = Game::new(7, 0);
        game.apply(TetrisInput::HardDrop);
        game.apply(TetrisInput::Restart);
        assert_eq!(filled_cells(&game), 4);
    }

    #[test]
    fn snapshot_overlays_the_active_piece_and_its_ghost() {
        let game: Game = Game::new(7, 0);
        let cells: Vec<u8> = game.snapshot().board.cells;
        assert_eq!(cells.len(), ROWS * COLUMNS);
        let without_ghost: Vec<u8> = game.board.cells_with(game.active, None);
        let non_empty = |cells: &[u8]| cells.iter().filter(|&&cell| cell != EMPTY).count();
        assert_eq!((non_empty(&without_ghost), non_empty(&cells)), (4, 8));
        assert!(cells.contains(&GHOST));
    }

    #[test]
    fn previewed_piece_spawns_next() {
        let mut game: Game = Game::new(7, 0);
        let upcoming: Tetromino = game.next;
        assert_eq!(game.snapshot().next.cells, upcoming.preview_cells());
        game.apply(TetrisInput::HardDrop);
        assert_eq!(game.active.map(|piece| piece.kind), Some(upcoming));
    }

    #[test]
    fn best_score_survives_restart() {
        let mut game: Game = Game::new(7, 500);
        while !game.snapshot().game_over {
            game.apply(TetrisInput::HardDrop);
        }
        game.apply(TetrisInput::Restart);
        assert_eq!(game.snapshot().best_score, 500);
    }
}
