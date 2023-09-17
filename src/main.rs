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
#[macroquad::main(conf)]
async fn main() {
    let mut game = game::Game::new().await;
    game.render().await;
    game.setup().await;

    let mut turn_count: u8 = 1;
    loop {
        println!("-----------------TURN {turn_count} -------------------");
        if game.turn().await {
            break;
        }
        turn_count += 1;
    }
}
