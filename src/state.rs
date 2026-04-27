// contains game parameters and timer logic
use crate::generators::MazeGenerator;
use crate::generators::dfs::Dfs;
use crate::generators::kruskals::Kruskals;
use crate::generators::prims::Prims;
use crate::maze::Maze;
use crate::player::Player;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub enum Algorithm {
    Dfs,
    Prims,
    Kruskals,
}

impl Algorithm {
    pub fn name(&self) -> &str {
        match self {
            Algorithm::Dfs => "Depth First Search",
            Algorithm::Prims => "Prim's Algorithm",
            Algorithm::Kruskals => "Kruskal's Algorithm",
        }
    }

    // converts enum to a Box that contains the actual struct
    pub fn generator(&self) -> Box<dyn MazeGenerator> {
        match self {
            Algorithm::Dfs => Box::new(Dfs),
            Algorithm::Prims => Box::new(Prims),
            Algorithm::Kruskals => Box::new(Kruskals),
        }
    }
}

pub struct MenuState {
    pub algorithm: Algorithm, // default is DFS
    pub size: usize,          // between 12 and 64
}

impl Default for MenuState {
    fn default() -> Self {
        MenuState {
            algorithm: Algorithm::Dfs,
            size: 12,
        }
    }
}

// GameState has different data fields for different stsates
pub enum GameState {
    Menu(MenuState), // menu display where player is choosing options
    Playing {
        // player is actively going through the maze
        maze: Maze,
        player: Player,
        algorithm: Algorithm,
        size: usize,
        started_at: Option<Instant>,
    },
    Finished {
        // results screen
        elapsed_secs: f64,
        algorithm: Algorithm,
        size: usize,
    },
}
