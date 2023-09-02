use std::fmt::Debug;

use macroquad::window::next_frame;
use strum::{IntoEnumIterator, EnumIter};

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
use placement::{place_city, place_village};

mod renderer;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq)]
pub enum PlayerColor {
    Red,
    Blue,
    Orange,
    Black,
    White, 
    Green,
}

#[derive(Debug)]
pub struct Player {
    id: usize,

    color: PlayerColor,
    hand: Vec<Resource>,
    roads: Vec<EdgeIdx>,
    settlements: Vec<NodeIdx>,
}

fn calc_player_score(p: &Player, board: &Board) -> u8 {
    let mut sum = 0;

    for pos in &p.settlements {
        let s = board.nodes.get(pos).expect("tried to get settlement outside of board?!")
                                                 .settlement.as_ref().expect("player claims ownership of unowned settlement");
        match s.settlement_type {
            SettlementType::Village => sum += 1,
            SettlementType::City => sum += 2,
        }
    }
    sum
}

const NUM_PLAYERS: usize = 4;

use renderer::conf;
#[macroquad::main(conf)]
async fn main() {
    let mut board = generation::generate_board();
    let mut colors = random_colors();
    let mut players = vec![];
    let mut scores = [0u8; NUM_PLAYERS];

    for id in 0..NUM_PLAYERS {
        let color = colors.pop().expect("Not enough colors for new player?");

        players.push( Player { id, color, hand: vec![], roads: vec![], settlements: vec![] } );
    }
    
    board.edges.get_mut(&((0u8,0u8), (1u8, 0u8))).unwrap().road = Some(players[0].color);
    board.edges.get_mut(&((0u8,0u8), (1u8, 1u8))).unwrap().road = Some(players[0].color);

    let mut renderer = renderer::Renderer::new(&mut board);
    renderer.initialize_font().await;
    renderer.render(&board).await;


    let mut turn: u8 = 1;
    'gameloop: loop {
        println!("-----------------TURN {turn} -------------------");
        for p in &mut players {
            loop {
                let a = input::get_valid_action(p, &mut board);

                match a {
                    Action::PlaceVillage => place_village(p, &mut board),
                    Action::PlaceCity    => place_city(p, &mut board),
                    Action::EndTurn      => break,
                    _ => unimplemented!()
                }


                scores[p.id] = calc_player_score(p, &board);
                if scores[p.id] >= 10 {
                    println!("{:?} won!", p.color);
                    break 'gameloop
                }
                
                renderer.render(&board).await;
            }                
            renderer.render(&board).await;
            println!()
        }
        turn += 1;
    }
}

fn random_colors() -> Vec<PlayerColor> {
    let mut colors: Vec<_> = PlayerColor::iter().collect();
    use rand::seq::SliceRandom;
    colors.shuffle(&mut rand::thread_rng());
    colors
}