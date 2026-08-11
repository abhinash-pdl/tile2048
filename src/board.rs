use rand::Rng;

pub const SIZE: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone)]
pub struct Board {
    pub grid: [[u32; SIZE]; SIZE],
    pub score: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct TileMove {
    pub from_row: usize,
    pub from_col: usize,
    pub to_row: usize,
    pub to_col: usize,
    pub value: u32,
    pub merged: bool,
}

pub struct MoveResult {
    pub moved: bool,
    pub moves: Vec<TileMove>,
    // (row, col, value) of the newly spawned tile, if the move was legal.
    pub spawned: Option<(usize, usize, u32)>,
}

impl Board {
    pub fn new() -> Self {
        let mut b = Board {
            grid: [[0; SIZE]; SIZE],
            score: 0,
        };
        b.spawn_tile();
        b.spawn_tile();
        b
    }

    pub fn spawn_tile(&mut self) -> bool {
        self.spawn_tile_internal().is_some()
    }

    fn spawn_tile_internal(&mut self) -> Option<(usize, usize, u32)> {
        let empties: Vec<(usize, usize)> = (0..SIZE)
            .flat_map(|r| (0..SIZE).map(move |c| (r, c)))
            .filter(|&(r, c)| self.grid[r][c] == 0)
            .collect();

        if empties.is_empty() {
            return None;
        }

        let mut rng = rand::thread_rng();
        let (r, c) = empties[rng.gen_range(0..empties.len())];
        let value = if rng.gen_bool(0.9) { 2 } else { 4 };
        self.grid[r][c] = value;
        Some((r, c, value))
    }

    fn slide_and_merge_left(row: [u32; SIZE]) -> ([u32; SIZE], u64, bool) {
        // 1. compact non-zero values
        let mut vals: Vec<u32> = row.iter().cloned().filter(|&v| v != 0).collect();

        let mut merged = Vec::with_capacity(SIZE);
        let mut score_gained: u64 = 0;
        let mut i = 0;
        while i < vals.len() {
            if i + 1 < vals.len() && vals[i] == vals[i + 1] {
                let new_val = vals[i] * 2;
                merged.push(new_val);
                score_gained += new_val as u64;
                i += 2;
            } else {
                merged.push(vals[i]);
                i += 1;
            }
        }

        while merged.len() < SIZE {
            merged.push(0);
        }

        let mut new_row = [0u32; SIZE];
        new_row.copy_from_slice(&merged[..SIZE]);

        let moved = new_row != row;
        (new_row, score_gained, moved)
    }

    fn reverse_row(row: [u32; SIZE]) -> [u32; SIZE] {
        let mut r = row;
        r.reverse();
        r
    }

    fn transpose(grid: &[[u32; SIZE]; SIZE]) -> [[u32; SIZE]; SIZE] {
        let mut t = [[0u32; SIZE]; SIZE];
        for r in 0..SIZE {
            for c in 0..SIZE {
                t[c][r] = grid[r][c];
            }
        }
        t
    }

    pub fn apply_move(&mut self, dir: Direction) -> bool {
        let mut moved_any = false;
        let mut total_score_gained: u64 = 0;

        match dir {
            Direction::Left => {
                for r in 0..SIZE {
                    let (new_row, gained, moved) = Self::slide_and_merge_left(self.grid[r]);
                    self.grid[r] = new_row;
                    moved_any |= moved;
                    total_score_gained += gained;
                }
            }
            Direction::Right => {
                for r in 0..SIZE {
                    let reversed = Self::reverse_row(self.grid[r]);
                    let (new_row, gained, moved) = Self::slide_and_merge_left(reversed);
                    self.grid[r] = Self::reverse_row(new_row);
                    moved_any |= moved;
                    total_score_gained += gained;
                }
            }
            Direction::Up => {
                let t = Self::transpose(&self.grid);
                let mut new_t = [[0u32; SIZE]; SIZE];
                for r in 0..SIZE {
                    let (new_row, gained, moved) = Self::slide_and_merge_left(t[r]);
                    new_t[r] = new_row;
                    moved_any |= moved;
                    total_score_gained += gained;
                }
                self.grid = Self::transpose(&new_t);
            }
            Direction::Down => {
                let t = Self::transpose(&self.grid);
                let mut new_t = [[0u32; SIZE]; SIZE];
                for r in 0..SIZE {
                    let reversed = Self::reverse_row(t[r]);
                    let (new_row, gained, moved) = Self::slide_and_merge_left(reversed);
                    new_t[r] = Self::reverse_row(new_row);
                    moved_any |= moved;
                    total_score_gained += gained;
                }
                self.grid = Self::transpose(&new_t);
            }
        }

        self.score += total_score_gained;

        if moved_any {
            self.spawn_tile();
        }

        moved_any
    }

    fn compute_line(line: [u32; SIZE]) -> ([u32; SIZE], Vec<(usize, usize, u32, bool)>, u64) {
        let vals: Vec<(u32, usize)> = line
            .iter()
            .enumerate()
            .filter(|&(_, &v)| v != 0)
            .map(|(i, &v)| (v, i))
            .collect();

        let mut new_line = [0u32; SIZE];
        let mut line_moves = Vec::new();
        let mut score_gained: u64 = 0;
        let mut dest = 0usize;
        let mut i = 0;

        while i < vals.len() {
            if i + 1 < vals.len() && vals[i].0 == vals[i + 1].0 {
                let merged_val = vals[i].0 * 2;
                line_moves.push((vals[i].1, dest, merged_val, true));
                line_moves.push((vals[i + 1].1, dest, merged_val, true));
                new_line[dest] = merged_val;
                score_gained += merged_val as u64;
                dest += 1;
                i += 2;
            } else {
                line_moves.push((vals[i].1, dest, vals[i].0, false));
                new_line[dest] = vals[i].0;
                dest += 1;
                i += 1;
            }
        }

        (new_line, line_moves, score_gained)
    }

    pub fn apply_move_tracked(&mut self, dir: Direction) -> MoveResult {
        let old_grid = self.grid;
        let mut moves: Vec<TileMove> = Vec::new();
        let mut total_score_gained: u64 = 0;

        match dir {
            Direction::Left => {
                for r in 0..SIZE {
                    let (new_line, line_moves, gained) = Self::compute_line(self.grid[r]);
                    self.grid[r] = new_line;
                    total_score_gained += gained;
                    for (from_i, to_i, value, merged) in line_moves {
                        moves.push(TileMove {
                            from_row: r,
                            from_col: from_i,
                            to_row: r,
                            to_col: to_i,
                            value,
                            merged,
                        });
                    }
                }
            }
            Direction::Right => {
                for r in 0..SIZE {
                    let reversed = Self::reverse_row(self.grid[r]);
                    let (new_reversed, line_moves, gained) = Self::compute_line(reversed);
                    self.grid[r] = Self::reverse_row(new_reversed);
                    total_score_gained += gained;
                    for (from_i, to_i, value, merged) in line_moves {
                        moves.push(TileMove {
                            from_row: r,
                            from_col: SIZE - 1 - from_i,
                            to_row: r,
                            to_col: SIZE - 1 - to_i,
                            value,
                            merged,
                        });
                    }
                }
            }
            Direction::Up => {
                let t = Self::transpose(&self.grid);
                let mut new_t = [[0u32; SIZE]; SIZE];
                for c in 0..SIZE {
                    let (new_line, line_moves, gained) = Self::compute_line(t[c]);
                    new_t[c] = new_line;
                    total_score_gained += gained;
                    for (from_i, to_i, value, merged) in line_moves {
                        moves.push(TileMove {
                            from_row: from_i,
                            from_col: c,
                            to_row: to_i,
                            to_col: c,
                            value,
                            merged,
                        });
                    }
                }
                self.grid = Self::transpose(&new_t);
            }
            Direction::Down => {
                let t = Self::transpose(&self.grid);
                let mut new_t = [[0u32; SIZE]; SIZE];
                for c in 0..SIZE {
                    let reversed = Self::reverse_row(t[c]);
                    let (new_reversed, line_moves, gained) = Self::compute_line(reversed);
                    new_t[c] = Self::reverse_row(new_reversed);
                    total_score_gained += gained;
                    for (from_i, to_i, value, merged) in line_moves {
                        moves.push(TileMove {
                            from_row: SIZE - 1 - from_i,
                            from_col: c,
                            to_row: SIZE - 1 - to_i,
                            to_col: c,
                            value,
                            merged,
                        });
                    }
                }
                self.grid = Self::transpose(&new_t);
            }
        }

        let moved = self.grid != old_grid;
        self.score += total_score_gained;

        let spawned = if moved {
            self.spawn_tile_internal()
        } else {
            None
        };

        MoveResult {
            moved,
            moves,
            spawned,
        }
    }

    pub fn has_won(&self) -> bool {
        self.grid.iter().flatten().any(|&v| v == 2048)
    }

    pub fn is_game_over(&self) -> bool {
        if self.grid.iter().flatten().any(|&v| v == 0) {
            return false;
        }
        for r in 0..SIZE {
            for c in 0..SIZE - 1 {
                if self.grid[r][c] == self.grid[r][c + 1] {
                    return false;
                }
            }
        }
        for c in 0..SIZE {
            for r in 0..SIZE - 1 {
                if self.grid[r][c] == self.grid[r + 1][c] {
                    return false;
                }
            }
        }
        true
    }

    pub fn print(&self) {
        println!("Score: {}", self.score);
        for row in self.grid.iter() {
            let line: Vec<String> = row
                .iter()
                .map(|&v| if v == 0 { "   .".to_string() } else { format!("{:4}", v) })
                .collect();
            println!("{}", line.join(" "));
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_from(grid: [[u32; SIZE]; SIZE]) -> Board {
        Board { grid, score: 0 }
    }

    #[test]
    fn slide_left_basic() {
        let (row, gained, moved) = Board::slide_and_merge_left([2, 0, 2, 0]);
        assert_eq!(row, [4, 0, 0, 0]);
        assert_eq!(gained, 4);
        assert!(moved);
    }

    #[test]
    fn slide_left_no_double_merge() {
        // 2 2 2 2 -> should merge into 4 4, not 8
        let (row, gained, moved) = Board::slide_and_merge_left([2, 2, 2, 2]);
        assert_eq!(row, [4, 4, 0, 0]);
        assert_eq!(gained, 8);
        assert!(moved);
    }

    #[test]
    fn slide_left_already_compact_no_move() {
        let (row, gained, moved) = Board::slide_and_merge_left([4, 2, 0, 0]);
        assert_eq!(row, [4, 2, 0, 0]);
        assert_eq!(gained, 0);
        assert!(!moved);
    }

    #[test]
    fn apply_move_left_full_board() {
        let mut b = board_from([
            [2, 2, 0, 0],
            [0, 4, 4, 0],
            [8, 0, 0, 8],
            [0, 0, 0, 0],
        ]);
        b.apply_move(Direction::Left);
       
        assert_eq!(b.grid[0][0], 4); // 2+2
        assert_eq!(b.grid[1][0], 8); // 4+4
        assert_eq!(b.grid[2][0], 16); // 8+8
        assert_eq!(b.score, 4 + 8 + 16);
    }

    #[test]
    fn apply_move_right_merges_correctly() {
        let mut b = board_from([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        b.apply_move(Direction::Right);
        assert_eq!(b.grid[0][3], 4);
        assert_eq!(b.grid[0][0], 0);
    }

    #[test]
    fn apply_move_up_merges_correctly() {
        let mut b = board_from([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        b.apply_move(Direction::Up);
        assert_eq!(b.grid[0][0], 4);
    }

    #[test]
    fn apply_move_down_merges_correctly() {
        let mut b = board_from([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        b.apply_move(Direction::Down);
        assert_eq!(b.grid[3][0], 4);
    }

    #[test]
    fn no_move_when_nothing_changes() {
        let mut b = board_from([
            [2, 4, 8, 16],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        let moved = b.apply_move(Direction::Left);
        assert!(!moved);
    }

    #[test]
    fn game_over_detection_true() {
        let b = board_from([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert!(b.is_game_over());
    }

    #[test]
    fn game_over_detection_false_has_empty() {
        let b = board_from([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 0],
        ]);
        assert!(!b.is_game_over());
    }

    #[test]
    fn game_over_detection_false_has_merge() {
        let b = board_from([
            [2, 2, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert!(!b.is_game_over());
    }

    #[test]
    fn win_detection() {
        let mut b = board_from([[0; SIZE]; SIZE]);
        assert!(!b.has_won());
        b.grid[0][0] = 2048;
        assert!(b.has_won());
    }

    #[test]
    fn spawn_tile_fills_empty_cell() {
        let mut b = board_from([[2; SIZE]; SIZE]);
        b.grid[0][0] = 0;
        let spawned = b.spawn_tile();
        assert!(spawned);
        assert_ne!(b.grid[0][0], 0);
    }

    #[test]
    fn spawn_tile_fails_on_full_board() {
        let mut b = board_from([[2; SIZE]; SIZE]);
        let spawned = b.spawn_tile();
        assert!(!spawned);
    }
}