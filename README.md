# Catan-RS

A digital implementation of the classic board game Settlers of Catan, written in Rust. The game features a 2D graphical representation of the board combined with a command-line interface for player inputs.

## Features

* **Complete Game Rules:** Implements core Catan mechanics including rolling for resources, building roads and settlements (villages/cities), and utilizing harbors.
* **Development Cards & Special Achievements:** Supports playing development cards (Knight, Monopoly, Year of Plenty, Road Building) and automatically calculates the "Longest Road" and "Largest Army" achievements.
* **Trading System:** Players can trade resources with the bank using standard or harbor rates, and propose custom trades with other players.
* **Procedural Board Generation:** Randomly generates the hexagonal board layout, including tile resources, dice numbers, and harbor locations, while avoiding clustering of high-value numbers (6 and 8).
* **Graphical Renderer:** Uses the `macroquad` crate to render the hex grid, dice, roads, and player settlements.

## Dependencies

* `macroquad` (0.4.2) - For 2D rendering and window management.
* `rand` (0.8.5) - For dice rolling and randomizing the board state.
* `strum` (0.25.0) - For iterating over enums like Resources and Player Colors.
* `itertools` (0.11.0) - For advanced iterator combinations and sorting.

## Usage

Run the game using Cargo. You can optionally pass the number of players as a command-line argument (defaults to 4 if omitted):

```bash
cargo run -- 4
