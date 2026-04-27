use super::MazeGenerator;
use crate::direction::Direction;
use crate::maze::Maze;
use crate::union_find::UnionFind;
use rand::prelude::*;

pub struct Kruskals;

impl MazeGenerator for Kruskals {
    fn generate(&self, maze: &mut Maze) {
        let mut rng = rand::rng();

        // build list of all internal walls
        //(row, col, dir) is the wall between(row, col) and its neighbor in direction dir
        let mut walls: Vec<(usize, usize, Direction)> = Vec::new();
        for row in 0..maze.height {
            for col in 0..maze.width {
                // only add down and right walls to avoid duplicates
                if row + 1 < maze.height {
                    walls.push((row, col, Direction::Down));
                }
                if col + 1 < maze.width {
                    walls.push((row, col, Direction::Right));
                }
            }
        }

        // shuffle all walls randomly
        walls.shuffle(&mut rng);

        // union find over all cells; idx = row * width + col
        let mut uf = UnionFind::new(maze.width * maze.height);

        for (row, col, dir) in walls {
            let (nr, nc) = dir.neighbor(row, col);
            let (nr, nc) = (nr as usize, nc as usize);

            let a = row * maze.width + col;
            let b = nr * maze.width + nc;

            // if the two cells aren't connected yet, remove the wall
            if !uf.connected(a, b) {
                uf.union(a, b);
                maze.remove_wall(row, col, dir);
            }
        }
    }
}
