// runs maze generation algorithm and contains relevant structs

use crate::direction::Direction;

#[derive(Clone, Copy)]
pub struct Cell {
    pub walls: [bool; 4], // [top, right, bottom, left]
    pub visited: bool,    // useful for maze generation graph-based algorithms (like DFS)
}

// maze struct with cell vector
pub struct Maze {
    pub width: usize,
    pub height: usize,
    cells: Vec<Cell>, // flat indexing for efficiency: index = row * width + col
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            walls: [true; 4], // walls on all sides
            visited: false,
        }
    }
}

impl Maze {
    pub fn new(width: usize, height: usize) -> Self {
        Maze {
            width,
            height,
            cells: vec![Cell::default(); width * height],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> &Cell {
        &self.cells[row * self.width + col]
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> &mut Cell {
        &mut self.cells[row * self.width + col]
    }

    pub fn remove_wall(&mut self, row: usize, col: usize, dir: Direction) {
        self.get_mut(row, col).walls[dir as usize] = false;
        let (neighbor_row, neighbor_col) = dir.neighbor(row, col);
        self.get_mut(neighbor_row as usize, neighbor_col as usize)
            .walls[dir.opposite() as usize] = false;
    }

    pub fn is_valid(&self, row: isize, col: isize) -> bool {
        row >= 0 && col >= 0 && row < self.height as isize && col < self.width as isize
    }

    pub fn reset_visited(&mut self) {
        for cell in &mut self.cells {
            cell.visited = false;
        }
    }
}
