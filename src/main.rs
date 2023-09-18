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

use std::iter::zip;

use itertools::Itertools;
use renderer::conf;
#[macroquad::main(conf)]
async fn main() {
    let mut game = game::Game::new().await;
    game.render().await;
    game.setup().await;

    let mut turn_count: u8 = 1;
    loop {
        let scores = game
            .players
            .iter()
            .map(|p| game::calc_player_score(p, &game.board))
            .sorted()
            .rev()
            .collect_vec();
        let mut score_msg = String::from("Scores: ");
        for (i, (p, s)) in zip(&game.players, &scores).enumerate() {
            score_msg += &format!("{:?}: {}", p.color, *s);
            if i != scores.len() - 1 {
                score_msg += ", ";
            }
        }

        println!("------------------ TURN {turn_count} ---------------------------");
        println!("{score_msg}");
        println!("------------------------------------------------------");

        if game.turn().await {
            break;
        }
        turn_count += 1;
    }
}
