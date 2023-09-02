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
    let mut game = game::Game::new().await;

    game.board.edges.get_mut(&((0u8,0u8), (1u8, 0u8))).unwrap().road = Some(game.players[0].color);
    game.board.edges.get_mut(&((0u8,0u8), (1u8, 1u8))).unwrap().road = Some(game.players[0].color);
    game.render().await;

    let mut turn_count: u8 = 1;
    loop {
        println!("-----------------TURN {turn_count} -------------------");
        if game.turn().await {
            break;
        }
        turn_count += 1;
    }
}


