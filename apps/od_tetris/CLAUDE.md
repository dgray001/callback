# od_tetris

Test app: exercises rendering, a gravity loop and per-keypress FFI calls.

## Rust engine
- `piece.rs` shapes and rotation (cells rotate about the piece origin, O never rotates), `board.rs` 10x20 grid and line clears, `randomizer.rs` seeded xorshift 7-bag, `game.rs` rules, `lib.rs` FFI.
- Rotation is simplified: try kicks `[0, -1, 1, -2, 2]` columns; no SRS tables.
- Scoring 100/300/500/800 x (level + 1); level = lines / 10; gravity 800 ms minus 60 ms per level, floor 100 ms.
- `Restart` only applies when the game is over, so a stray `0` cannot wipe a game.
- `TetrisSnapshot.board` / `.next` are `CellGrid`s (row-major), `0` empty, `1..=7` tetromino colour index, `8` ghost (landing position). `next` is a 4x2 preview of the queued piece.
- Best score lives in the private document `tetris/scores` (`best`), loaded on construction and saved whenever a move raises it.

## Android
- `TetrisActivity` reschedules one gravity `Runnable` after every render and stops it in `onPause`.
- `TetrisKeys.kt` maps D-pad and number keys (4/6 move, 2 rotate, 8 soft drop, 5 or centre hard drop, 0 restart). Revisit once real key codes are read from the phone.
- `BoardView` draws any `CellGrid` (board and next preview); colours are indexed by cell value, index 0 is the background, 8 the ghost.
