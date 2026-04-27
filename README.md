# Maze Game

A maze game built in Rust using the [macroquad](https://macroquad.rs/) game library.

## Features

- Three maze generation algorithms:
  - **Depth-First Search (DFS)** — produces long, winding corridors with few dead ends
  - **Prim's Algorithm** — produces branchy mazes with many short dead ends
  - **Kruskal's Algorithm** — produces uniform mazes with no directional bias
- Adjustable maze size from 12x12 to 64x64; GUI uses macroquad crate
- Timer that starts on first keypress and stops when you reach the goal.
- Navigate with arrow keys
- Win page displays elapsed time and allows you to play again.

## How to Build and Run

### Prerequisites
- [Rust](https://rustup.rs/) (stable)

### Run
```bash
cargo run
```

## How to Play

1. Select a maze generation algorithm
2. Choose a maze size with the slider
3. Click **START**
4. Navigate from the **red circle** (top left) to the **green circle** (bottom right) using the arrow keys
5. Your time is displayed when you reach the goal
6. Click **PLAY AGAIN** to try again with a new maze

## Screenshots

### Menu
![Menu](images/menu.png)

### Gameplay: 3 Different Mazes
![Maze Types](images/maze_results.png)
![Gameplay](images/gameplay.png)

### Win Screen
![Win Screen](images/win.png)