uniffi::setup_scaffolding!();

mod board;
mod game;
mod piece;
mod randomizer;

use std::sync::{Arc, Mutex};

use callback_infrastructure::automerge::transaction::Transactable;
use callback_infrastructure::automerge::{ROOT, ReadDoc, Value};
use callback_infrastructure::{CallbackError, DocumentKey, Documents, journal, lock};

use game::Game;
pub use game::{CellGrid, TetrisInput, TetrisSnapshot};

const SCORES: DocumentKey<'static> = DocumentKey::private("tetris/scores");
const BEST_SCORE: &str = "best";

#[derive(uniffi::Object)]
pub struct TetrisGame {
    game: Mutex<Game>,
    documents: Arc<Documents>,
}

#[uniffi::export]
impl TetrisGame {
    #[uniffi::constructor]
    pub fn new(seed: u64, documents: Arc<Documents>) -> Result<Self, CallbackError> {
        let best_score: u32 = documents
            .read(SCORES, |document| {
                Ok(match document.get(ROOT, BEST_SCORE)? {
                    Some((Value::Scalar(value), _)) => {
                        value.as_u64().and_then(|best| u32::try_from(best).ok())
                    }
                    _ => None,
                })
            })?
            .unwrap_or(0);
        Ok(Self {
            game: Mutex::new(Game::new(seed, best_score)),
            documents,
        })
    }

    pub fn apply(&self, input: TetrisInput) -> Result<TetrisSnapshot, CallbackError> {
        self.advance(|game: &mut Game| game.apply(input))
    }

    pub fn tick(&self) -> Result<TetrisSnapshot, CallbackError> {
        self.advance(Game::tick)
    }

    pub fn snapshot(&self) -> TetrisSnapshot {
        lock(&self.game).snapshot()
    }
}

impl TetrisGame {
    fn advance(&self, step: impl FnOnce(&mut Game)) -> Result<TetrisSnapshot, CallbackError> {
        let mut game = lock(&self.game);
        let before: TetrisSnapshot = game.snapshot();
        step(&mut game);
        let snapshot: TetrisSnapshot = game.snapshot();
        if snapshot.game_over && !before.game_over {
            journal::record("tg", &[&snapshot.score, &snapshot.lines, &snapshot.level]);
        }
        if snapshot.best_score > before.best_score {
            let best: u64 = u64::from(snapshot.best_score);
            self.documents
                .change(SCORES, |document| document.put(ROOT, BEST_SCORE, best))?;
        }
        Ok(snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_best_score_is_loaded() -> Result<(), CallbackError> {
        let documents: Arc<Documents> = Documents::in_memory()?;
        documents.change(SCORES, |document| document.put(ROOT, BEST_SCORE, 300_u64))?;
        let game: TetrisGame = TetrisGame::new(7, documents)?;
        assert_eq!(game.snapshot().best_score, 300);
        Ok(())
    }
}
