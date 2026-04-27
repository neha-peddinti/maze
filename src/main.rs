// This is the macroquad tutorial I used: https://mq.agical.se/index.html

use macroquad::prelude::*;
use std::sync::OnceLock;
use std::time::Instant;

mod direction;
mod draw;
mod generators;
mod maze;
mod player;
mod state;
mod union_find;

use crate::direction::Direction;
use crate::draw::text_button;
use crate::maze::Maze;
use crate::player::Player;
use crate::state::{Algorithm, GameState, MenuState};

static FONT: OnceLock<Font> = OnceLock::new();

#[macroquad::main("Maze Game")]
async fn main() {
    FONT.set(
        load_ttf_font("assets/Nunito-VariableFont_wght.ttf")
            .await
            .unwrap(),
    )
    .unwrap();

    let mut game_state = GameState::Menu(MenuState::default());

    loop {
        clear_background(BLACK);

        game_state = match game_state {
            GameState::Menu(menu) => update_menu(menu),
            GameState::Playing {
                maze,
                player,
                started_at,
                algorithm,
                size,
            } => update_playing(maze, player, algorithm, size, started_at),
            GameState::Finished {
                elapsed_secs,
                algorithm,
                size,
            } => update_finished(elapsed_secs, algorithm, size),
        };

        next_frame().await;
    }
}

pub fn update_menu(mut menu: MenuState) -> GameState {
    draw_text_ex(
        "MAZE",
        screen_width() / 2.0 - 100.0,
        80.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 60,
            color: WHITE,
            ..Default::default()
        },
    );

    draw::slider(
        "Maze Size",
        screen_width() / 2.0 - 100.0,
        160.0,
        300.0,
        12,
        64,
        &mut menu.size,
    );

    // algorithm buttons
    let btn_x = screen_width() / 2.0 - 100.0;
    draw_text_ex(
        "Algorithm:",
        btn_x,
        240.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 24,
            color: GRAY,
            ..Default::default()
        },
    );

    let algorithms = [Algorithm::Dfs, Algorithm::Prims, Algorithm::Kruskals];
    for (i, alg) in algorithms.iter().enumerate() {
        let y = 260.0 + i as f32 * 50.0;
        let color = if menu.algorithm == *alg { GREEN } else { WHITE };
        if text_button(alg.name(), btn_x, y, 28.0, color) {
            menu.algorithm = *alg;
        }
    }

    // start button
    if text_button("START", screen_width() / 2.0 - 50.0, 460.0, 36.0, WHITE) {
        let size = menu.size;
        let algorithm = menu.algorithm;
        let mut maze = Maze::new(size, size);
        algorithm.generator().generate(&mut maze);

        maze.reset_visited();

        return GameState::Playing {
            maze,
            player: Player::new(0, 0),
            algorithm,
            size,
            started_at: None,
        };
    }

    GameState::Menu(menu)
}

pub fn update_playing(
    maze: Maze,
    mut player: Player,
    algorithm: crate::state::Algorithm,
    size: usize,
    mut started_at: Option<Instant>,
) -> GameState {
    // start timer on first keypress
    if started_at.is_none()
        && (is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::Down)
            || is_key_pressed(KeyCode::Left)
            || is_key_pressed(KeyCode::Right))
    {
        started_at = Some(Instant::now());
    }

    // move on arrow key press
    if is_key_pressed(KeyCode::Up) {
        player.walk(Direction::Up, &maze);
    }
    if is_key_pressed(KeyCode::Down) {
        player.walk(Direction::Down, &maze);
    }
    if is_key_pressed(KeyCode::Left) {
        player.walk(Direction::Left, &maze);
    }
    if is_key_pressed(KeyCode::Right) {
        player.walk(Direction::Right, &maze);
    }

    // draw
    draw::draw_maze(&maze);
    draw::draw_ends(&maze);
    draw::draw_player(&player, &maze);

    // check win
    if player.row == maze.height - 1 && player.col == maze.width - 1 {
        let elapsed = started_at.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
        return GameState::Finished {
            elapsed_secs: elapsed,
            algorithm,
            size,
        };
    }

    GameState::Playing {
        maze,
        player,
        started_at,
        algorithm,
        size,
    }
}

pub fn update_finished(
    elapsed_secs: f64,
    algorithm: crate::state::Algorithm,
    size: usize,
) -> GameState {
    let cx = screen_width() / 2.0 - 140.0;
    draw_text_ex(
        "You win!",
        cx,
        160.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 60,
            color: GREEN,
            ..Default::default()
        },
    );
    draw_text_ex(
        &format!("Time: {:.2}s", elapsed_secs),
        cx,
        240.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 36,
            color: WHITE,
            ..Default::default()
        },
    );
    draw_text_ex(
        &format!("Algorithm: {}", algorithm.name()),
        cx,
        290.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 28,
            color: WHITE,
            ..Default::default()
        },
    );
    draw_text_ex(
        &format!("Size: {}x{}", size, size),
        cx,
        330.0,
        TextParams {
            font: Some(FONT.get().unwrap()),
            font_size: 28,
            color: WHITE,
            ..Default::default()
        },
    );

    if text_button("PLAY AGAIN", cx, 390.0, 36.0, WHITE) {
        return GameState::Menu(MenuState::default());
    }

    GameState::Finished {
        elapsed_secs,
        algorithm,
        size,
    }
}
