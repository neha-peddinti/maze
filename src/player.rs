// player struct and logic

use crate::direction::Direction;
use crate::maze::Maze;

// player struct contains player's position
pub struct Player {
    pub col: usize,
    pub row: usize,
}

impl Player {
    pub fn new(row: usize, col: usize) -> Self {
        Player { row, col }
    }

    pub fn walk(&mut self, dir: Direction, maze: &Maze) {
        if maze.get(self.row, self.col).walls[dir as usize] {
            return; // can't move because of wall
        }

        let (neighbor_row, neighbor_col) = dir.neighbor(self.row, self.col);
        self.row = neighbor_row as usize;
        self.col = neighbor_col as usize;
    }
}
