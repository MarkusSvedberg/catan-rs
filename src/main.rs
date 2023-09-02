use std::fmt::Debug;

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

#[derive(Debug)]
enum IllegalPlacementError {
    Occupied,
    NotOwner,
    AlreadyCity,
    NoSettlement,
}

fn place_village(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input(p, "Enter village location", &mut board.nodes);
    if node.settlement.is_none() {
        node.settlement = Some( Settlement { settlement_type: SettlementType::Village, index: node.index, player: p.color } );

        p.settlements.push(node.index);
        Ok(())
    } else {
        Err(IllegalPlacementError::Occupied)
    }
}

fn place_city(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input(p, "Enter city location", &mut board.nodes);

    if let Some(s) = &mut node.settlement {
        if s.settlement_type == SettlementType::City {
            return Err(IllegalPlacementError::AlreadyCity)
        }

        if s.player != p.color {
            return Err(IllegalPlacementError::NotOwner)
        }

        s.settlement_type = SettlementType::City;  
        Ok(())          
    } else {
        return Err(IllegalPlacementError::NoSettlement)
    }
}

const NUM_PLAYERS: usize = 4;

fn main() {
    let mut board = generation::generate_board();
    let mut colors = random_colors();
    let mut players = vec![];
    let mut scores = [0u8; NUM_PLAYERS];

    for id in 0..NUM_PLAYERS {
        let color = colors.pop().expect("Not enough colors for new player?");

        players.push( Player { id, color, hand: vec![], roads: vec![], settlements: vec![] } );
    }
    
    scores[(NUM_PLAYERS-1) as usize] = 10;

    'gameloop: loop {
        for p in &mut players {
            let mut res = place_village(p, &mut board);
            while res.is_err() {
                println!("Invalid Placement: {:?}, try again", res.err().unwrap());
                res = place_village(p, &mut board);
            }

            let mut res: Result<(), IllegalPlacementError> = place_city(p, &mut board);
            while res.is_err() {
                println!("Invalid Placement: {:?}, try again", res.err().unwrap());
                res = place_city(p, &mut board);
            }

            scores[p.id] = calc_player_score(p, &board);

            node::print_nodes(&board.nodes);

            if scores[p.id] >= 10 {
                println!("{:?} won!", p.color);
                break 'gameloop
            }
        }
    }
}

fn random_colors() -> Vec<PlayerColor> {
    let mut colors: Vec<_> = PlayerColor::iter().collect();
    use rand::seq::SliceRandom;
    colors.shuffle(&mut rand::thread_rng());
    colors
}