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

use std::env;
use std::iter::zip;

use itertools::Itertools;
use renderer::conf;
#[macroquad::main(conf)]
async fn main() {
    let mut args = env::args();
    let num_players = {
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
    };

    let mut game = game::Game::new(num_players).await;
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
