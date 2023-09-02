mod face;
mod node;
mod edge;
mod generation;
mod board;
mod input;

mod placement;
mod renderer;
mod game;

use renderer::conf;
#[macroquad::main(conf)]
async fn main() {
    use game::Game;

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


