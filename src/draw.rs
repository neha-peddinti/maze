// contains macroquad draw functions for GUI

use crate::FONT;
use crate::direction::Direction;
use crate::maze::Maze;
use crate::player::Player;
use macroquad::prelude::*;

fn cell_size(maze: &Maze) -> f32 {
    (screen_width() / maze.width as f32)
        .min(screen_height() / maze.height as f32)
        .floor()
}

pub fn draw_maze(maze: &Maze) {
    let cs = cell_size(maze);
    let color = WHITE;
    let thickness = 2.0;

    for row in 0..maze.height {
        for col in 0..maze.width {
            let cell = maze.get(row, col);
            let x = col as f32 * cs;
            let y = row as f32 * cs;

            if cell.walls[Direction::Up as usize] {
                draw_line(x, y, x + cs, y, thickness, color);
            }
            if cell.walls[Direction::Right as usize] {
                draw_line(x + cs, y, x + cs, y + cs, thickness, color);
            }
            if cell.walls[Direction::Down as usize] {
                draw_line(x, y + cs, x + cs, y + cs, thickness, color);
            }
            if cell.walls[Direction::Left as usize] {
                draw_line(x, y, x, y + cs, thickness, color);
            }
        }
    }
}

pub fn draw_ends(maze: &Maze) {
    let cs = cell_size(maze);
    let radius = cs * 0.3;

    // starting point: red circle at top left
    draw_circle(cs * 0.5, cs * 0.5, radius, RED);

    // goal point: green circle at bottom right
    let gx = (maze.width - 1) as f32 * cs + cs * 0.5;
    let gy = (maze.height - 1) as f32 * cs + cs * 0.5;
    draw_circle(gx, gy, radius, GREEN);
}

pub fn draw_player(player: &Player, maze: &Maze) {
    let cs = cell_size(maze);
    let x = player.col as f32 * cs + cs * 0.5;
    let y = player.row as f32 * cs + cs * 0.5;
    draw_circle(x, y, cs * 0.3, BLUE);
}

pub fn text_button(label: &str, x: f32, y: f32, font_size: f32, color: Color) -> bool {
    let font = FONT.get().unwrap();
    let text_size = measure_text(label, None, font_size as u16, 1.0);
    let rect = Rect::new(x, y - text_size.offset_y, text_size.width, text_size.height);
    draw_text_ex(
        label,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: font_size as u16,
            color,
            ..Default::default()
        },
    );
    rect.contains(mouse_position().into()) && is_mouse_button_pressed(MouseButton::Left)
}

pub fn slider(label: &str, x: f32, y: f32, width: f32, min: usize, max: usize, value: &mut usize) {
    let font = FONT.get().unwrap();
    let slider_height = 6.0;
    let thumb_radius = 10.0;
    let slider_y = y + thumb_radius;

    draw_text_ex(
        &format!("{}: {}", label, value),
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: 24,
            color: WHITE,
            ..Default::default()
        },
    );

    // draw slider
    draw_rectangle(
        x,
        slider_y - slider_height / 2.0,
        width,
        slider_height,
        GRAY,
    );

    // calculate thumb position
    let t = (*value - min) as f32 / (max - min) as f32;
    let thumb_x = x + t * width;

    // draw thumb
    draw_circle(thumb_x, slider_y, thumb_radius, WHITE);

    // handle click/drag
    let (mx, my) = mouse_position();
    let on_slider = mx >= x - thumb_radius
        && mx <= x + width + thumb_radius
        && my >= slider_y - thumb_radius
        && my <= slider_y + thumb_radius;

    if on_slider && is_mouse_button_down(MouseButton::Left) {
        let t = ((mx - x) / width).clamp(0.0, 1.0);
        *value = (min as f32 + t * (max - min) as f32).round() as usize;
    }
}
