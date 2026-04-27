// algorithm source: https://weblog.jamisbuck.org/2011/1/10/maze-generation-prim-s-algorithm

use rand::prelude::*;

use super::MazeGenerator;
use crate::direction::Direction;
use crate::maze::Maze;

pub struct Prims;

impl MazeGenerator for Prims {
    fn generate(&self, maze: &mut Maze) {
        let mut rng = rand::rng();

        // set of walls that you can pass through to extend the maze
        let mut frontier: Vec<(usize, usize, Direction)> = Vec::new();

        // start from top left
        maze.get_mut(0, 0).visited = true;
        add_frontier(0, 0, maze, &mut frontier);

        while !frontier.is_empty() {
            // pick a random frontier wall
            frontier.shuffle(&mut rng);
            let (row, col, dir) = frontier.remove(0);

            // find the neighbor on the other side of the wall
            let (nr, nc) = dir.neighbor(row, col);
            let (nr, nc) = (nr as usize, nc as usize);

            // if that neighbor is unvisited, remove the wall
            if !maze.get(nr, nc).visited {
                maze.remove_wall(row, col, dir);
                maze.get_mut(nr, nc).visited = true;
                add_frontier(nr, nc, maze, &mut frontier);
            }
        }
    }
}

fn add_frontier(
    row: usize,
    col: usize,
    maze: &Maze,
    frontier: &mut Vec<(usize, usize, Direction)>,
) {
    for dir in Direction::all() {
        let (nr, nc) = dir.neighbor(row, col);
        if maze.is_valid(nr, nc) {
            let (nr, nc) = (nr as usize, nc as usize);
            if !maze.get(nr, nc).visited {
                frontier.push((row, col, dir));
            }
        }
    }
}
