mod action;
mod board;
mod edge;
mod face;
mod game;
mod generation;
mod input;
mod node;
mod placement;
mod renderer;

use renderer::conf;
use std::env;
#[macroquad::main(conf)]
async fn main() {
    let num_players = parse_args();

    let mut game = game::Game::new(num_players).await;
    game.render().await;
    game.setup().await;

    let mut turn_count: usize = 1;
    loop {
        if game.turn(turn_count).await {
            break;
        }
        turn_count += 1;
    }
}

fn parse_args() -> usize {
    let mut args = env::args();
    args.next(); //program name
    if args.len() == 0 {
        4
    } else if args.len() == 1 {
        args.next()
            .unwrap()
            .parse::<usize>()
            .expect("USAGE: ./catan <number of players>")
    } else {
        panic!("Too many arguments passed")
    }
}
