use super::MazeGenerator;
use crate::direction::Direction;
use crate::maze::Maze;
use rand::prelude::*;

pub struct Dfs;

impl MazeGenerator for Dfs {
    fn generate(&self, maze: &mut Maze) {
        let mut stack: Vec<(usize, usize)> = Vec::new();
        stack.push((0, 0));
        maze.get_mut(0, 0).visited = true;

        while let Some(&(row, col)) = stack.last() {
            // add unvisited neighbors of current cell to stack
            let mut neighbors: Vec<(usize, usize, Direction)> = Vec::new();
            for dir in Direction::all() {
                let (nr, nc) = dir.neighbor(row, col);
                if maze.is_valid(nr, nc) {
                    let (nr, nc) = (nr as usize, nc as usize);
                    if !maze.get(nr, nc).visited {
                        neighbors.push((nr, nc, dir));
                    }
                }
            }

            if neighbors.is_empty() {
                stack.pop();
            } else {
                // pick a random neighbor
                let mut rng = rand::rng();
                let idx = rng.random_range(0..neighbors.len());

                // remove wall in that direction and add neighbor to stack
                let (nr, nc, dir) = neighbors[idx];
                maze.remove_wall(row, col, dir);
                maze.get_mut(nr, nc).visited = true;
                stack.push((nr, nc));
            }
        }
    }
}
