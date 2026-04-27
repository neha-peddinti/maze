// This file defines the MazeGenerator type

use crate::maze::Maze;

pub mod dfs;
pub mod kruskals;
pub mod prims;

pub trait MazeGenerator {
    fn generate(&self, maze: &mut Maze);
}
