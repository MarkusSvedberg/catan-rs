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

use crate::{game::Card, node::NodeIdx};
#[macroquad::main(conf)]
async fn main() {
    let mut game = game::Game::new().await;
    game.render().await;

    //game.board.edges.get_mut(&((0u8,0u8), (1u8, 0u8))).unwrap().road = Some(game.players[0].color);
    //game.board.edges.get_mut(&((0u8,0u8), (1u8, 1u8))).unwrap().road = Some(game.players[0].color);

    use board::Resource;
    for r in [Resource::Brick, Resource::Wood, Resource::Sheep, Resource::Wheat, Resource::Ore] {
        game.players[0].hand[r as usize] += 3;
    }    
    game.players[1].cards.push(Card::RoadBuiling);
    game.players[1].cards.push(Card::Point);

    game.players[1].cards.push(Card::Point);
    game.players[1].cards.push(Card::Point);


    for i in 0..game::NUM_PLAYERS {
        // do placement
        let idx: NodeIdx = placement::place_village_initial(&mut game.players[i], &mut game.board);
        game.render().await;

        placement::place_road_initial(i, &mut game, idx);
        game.render().await;
    }

    for i in (0..game::NUM_PLAYERS).rev() {
        // do 2nd placement
        // give resources
        let idx: NodeIdx = placement::place_village_initial(&mut game.players[i], &mut game.board);
        game.render().await;

        placement::place_road_initial(i, &mut game, idx);
        game.render().await;
    }

    let mut turn_count: u8 = 1;
    loop {
        println!("-----------------TURN {turn_count} -------------------");
        if game.turn().await {
            break;
        }
        turn_count += 1;
    }
}


