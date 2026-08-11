use macroquad::prelude::*;

mod board;
use board::{Board, Direction, SIZE};

const TILE: f32 = 100.0;
const GAP: f32 = 10.0;
const MARGIN: f32 = 20.0;
const BOARD_TOP: f32 = 60.0;

const ANIM_DURATION: f32 = 0.15;
const SLIDE_DURATION: f32 = 0.10;
const CORNER_RADIUS: f32 = 8.0;


fn draw_tile(x: f32, y: f32, value: u32, scale: f32) {
    let size = TILE * scale;
    let offset = (TILE - size) / 2.0;
    draw_rounded_rectangle(x + offset, y + offset, size, size, CORNER_RADIUS * scale, tile_color(value));

    let label = value.to_string();
    let font_size = (32.0 * scale) as u16;
    let dims = measure_text(&label, None, font_size, 1.0);
    let text_x = x + (TILE - dims.width) / 2.0;
    let text_y = y + (TILE + dims.height) / 2.0;
    draw_text(&label, text_x, text_y, font_size as f32, text_color(value));
}


fn draw_rounded_rectangle(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    let r = radius.min(w / 2.0).min(h / 2.0);

    // center cross
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, w, h - 2.0 * r, color);

    // four corners
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

struct ActiveSlide {
    from_x: f32,
    from_y: f32,
    to_x: f32,
    to_y: f32,
    value: u32,
}

#[derive(PartialEq)]
enum GameState {
    Playing,
    Won,        
    GameOver,
}

fn tile_color(value: u32) -> Color {
    match value {
        0 => Color::from_rgba(204, 192, 179, 255),      // empty slot
        2 => Color::from_rgba(238, 228, 218, 255),
        4 => Color::from_rgba(237, 224, 200, 255),
        8 => Color::from_rgba(242, 177, 121, 255),
        16 => Color::from_rgba(245, 149, 99, 255),
        32 => Color::from_rgba(246, 124, 95, 255),
        64 => Color::from_rgba(246, 94, 59, 255),
        128 => Color::from_rgba(237, 207, 114, 255),
        256 => Color::from_rgba(237, 204, 97, 255),
        512 => Color::from_rgba(237, 200, 80, 255),
        1024 => Color::from_rgba(237, 197, 63, 255),
        2048 => Color::from_rgba(237, 194, 46, 255),
        _ => Color::from_rgba(60, 58, 50, 255),
    }
}

fn text_color(value: u32) -> Color {
    if value <= 4 {
        Color::from_rgba(119, 110, 101, 255)
    } else {
        WHITE
    }
}

fn cell_position(row: usize, col: usize) -> (f32, f32) {
    let x = MARGIN + col as f32 * (TILE + GAP);
    let y = BOARD_TOP + row as f32 * (TILE + GAP);
    (x, y)
}

fn draw_overlay(headline: &str, hint: &str, board_w: f32, board_h: f32) {
    draw_rectangle(
        0.0,
        0.0,
        board_w,
        board_h,
        Color::from_rgba(238, 228, 218, 180), // translucent cream
    );

    let headline_size = 40;
    let dims = measure_text(headline, None, headline_size, 1.0);
    draw_text(
        headline,
        (board_w - dims.width) / 2.0,
        board_h / 2.0,
        headline_size as f32,
        Color::from_rgba(60, 58, 50, 255),
    );

    let hint_size = 22;
    let hint_dims = measure_text(hint, None, hint_size, 1.0);
    draw_text(
        hint,
        (board_w - hint_dims.width) / 2.0,
        board_h / 2.0 + 40.0,
        hint_size as f32,
        Color::from_rgba(119, 110, 101, 255),
    );
}


fn high_score_path() -> std::path::PathBuf {
    let base = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            std::path::PathBuf::from(home).join(".local/share")
        });
    base.join("tile2048").join("highscore.txt")
}

fn load_best_score() -> u64 {
    std::fs::read_to_string(high_score_path())
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

fn save_best_score(score: u64) {
    let path = high_score_path();
    if let Some(dir) = path.parent() {
      
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, score.to_string());
}

fn window_conf() -> Conf {
   
    let grid_size = SIZE as f32 * TILE + (SIZE as f32 - 1.0) * GAP;
    let board_w = MARGIN * 2.0 + grid_size;
    let board_h = BOARD_TOP + grid_size + MARGIN;

    Conf {
        window_title: "2048".to_owned(),
        window_width: board_w as i32,
        window_height: board_h as i32,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Board::new();
    let mut state = GameState::Playing;
    let mut best_score: u64 = load_best_score();

    let mut anim_timers: [[f32; SIZE]; SIZE] = [[0.0; SIZE]; SIZE];

    let mut active_slides: Vec<ActiveSlide> = Vec::new();
    let mut slide_timer: f32 = 0.0;
    let mut pending_pop: Vec<(usize, usize)> = Vec::new();

    let grid_size = SIZE as f32 * TILE + (SIZE as f32 - 1.0) * GAP;

    let board_w = MARGIN * 2.0 + grid_size;
    let board_h = BOARD_TOP + grid_size + MARGIN;

    loop {
        let dt = get_frame_time();

        let dir = if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            Some(Direction::Left)
        } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            Some(Direction::Right)
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            Some(Direction::Up)
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            Some(Direction::Down)
        } else {
            None
        };

        if is_key_pressed(KeyCode::R) {
            game = Board::new();
            state = GameState::Playing;
            anim_timers = [[0.0; SIZE]; SIZE];
            active_slides.clear();
            slide_timer = 0.0;
            pending_pop.clear();
        }

        
        if let Some(d) = dir {
            if (state == GameState::Playing || state == GameState::Won) && slide_timer <= 0.0 {
                let result = game.apply_move_tracked(d);

                if result.moved {
                    active_slides.clear();
                    pending_pop.clear();

                    for mv in &result.moves {
                        let (fx, fy) = cell_position(mv.from_row, mv.from_col);
                        let (tx, ty) = cell_position(mv.to_row, mv.to_col);
                        active_slides.push(ActiveSlide {
                            from_x: fx,
                            from_y: fy,
                            to_x: tx,
                            to_y: ty,
                            value: mv.value,
                        });
                        if mv.merged {
                            pending_pop.push((mv.to_row, mv.to_col));
                        }
                    }

                    if let Some((r, c, _)) = result.spawned {
                      
                        pending_pop.push((r, c));
                    }

                    slide_timer = SLIDE_DURATION;

                    if game.score > best_score {
                        best_score = game.score;
                        save_best_score(best_score);
                    }

                    if state == GameState::Playing && game.has_won() {
                        state = GameState::Won;
                    } else if game.is_game_over() {
                        state = GameState::GameOver;
                    }
                }
            }
        }

        if slide_timer > 0.0 {
            slide_timer = (slide_timer - dt).max(0.0);
            if slide_timer <= 0.0 {
                // slide just finished: trigger the pop effect on merged/spawned cells
                for (r, c) in pending_pop.drain(..) {
                    anim_timers[r][c] = ANIM_DURATION;
                }
                active_slides.clear();
            }
        }

        for r in 0..SIZE {
            for c in 0..SIZE {
                if anim_timers[r][c] > 0.0 {
                    anim_timers[r][c] = (anim_timers[r][c] - dt).max(0.0);
                }
            }
        }

        // --- drawing ---
        clear_background(Color::from_rgba(250, 248, 239, 255));
        draw_rounded_rectangle(0.0, 0.0, board_w, board_h, 14.0, Color::from_rgba(187, 173, 160, 255));

        draw_text(
            &format!("Score: {}", game.score),
            MARGIN,
            32.0,
            28.0,
            Color::from_rgba(50, 50, 50, 255),
        );
        draw_text(
            &format!("Best: {}", best_score),
            board_w - 160.0,
            32.0,
            28.0,
            Color::from_rgba(50, 50, 50, 255),
        );

        for row in 0..SIZE {
            for col in 0..SIZE {
                let (x, y) = cell_position(row, col);
                draw_rounded_rectangle(x, y, TILE, TILE, CORNER_RADIUS, tile_color(0));
            }
        }

        if slide_timer > 0.0 {
            
            let t = 1.0 - (slide_timer / SLIDE_DURATION); // 0.0 = just started, 1.0 = arrived
            for anim in &active_slides {
                let x = anim.from_x + (anim.to_x - anim.from_x) * t;
                let y = anim.from_y + (anim.to_y - anim.from_y) * t;
                draw_tile(x, y, anim.value, 1.0);
            }
        } else {
           
            for row in 0..SIZE {
                for col in 0..SIZE {
                    let value = game.grid[row][col];
                    if value == 0 {
                        continue;
                    }
                    let (x, y) = cell_position(row, col);
                    let t = anim_timers[row][col] / ANIM_DURATION; // 1.0 = just popped, 0.0 = settled
                    let scale = 1.0 - 0.3 * t;
                    draw_tile(x, y, value, scale);
                }
            }
        }

        match state {
            GameState::Won => draw_overlay("You reached 2048!", "Press any move key to keep playing, or R to restart", board_w, board_h),
            GameState::GameOver => draw_overlay("Game Over", "Press R to restart", board_w, board_h),
            GameState::Playing => {}
        }

        next_frame().await;
    }
}