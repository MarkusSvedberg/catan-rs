use std::fmt::Debug;

use strum::EnumIter;

mod face;

mod node;
use node::{NodeIdx, Node, NodeMap};

mod edge;
use edge::{EdgeIdx, Edge, EdgeMap};

mod generation;
mod board;
use board::{Board, Resource, Settlement, SettlementType};

mod input;
use input::Action;

mod placement;
mod renderer;
use renderer::Renderer;

mod game;
use game::Game;

use renderer::conf;
#[macroquad::main(conf)]
async fn main() {
    let mut game = Game::new();

    game.renderer.initialize_font().await;
    game.renderer.render(&game.board).await;

    let mut turn_count: u8 = 1;
    loop {
        println!("-----------------TURN {turn_count} -------------------");
        if game.turn().await {
            break;
        }
        turn_count += 1;
    }
}


