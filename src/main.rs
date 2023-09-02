use std::{collections::HashMap, fmt::Debug};

use strum::{IntoEnumIterator, EnumIter};

mod face;
use face::{FaceIdx, Face, FaceMap};

mod node;
use node::{NodeIdx, Node, NodeMap};

mod edge;
use edge::{EdgeIdx, Edge, EdgeMap};

mod generation;
mod board;
use board::Resource;

#[derive(Debug, Clone, Copy, EnumIter)]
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
    color: PlayerColor,
    hand: Vec<Resource>,
    roads: Vec<EdgeIdx>,
    settlements: Vec<NodeIdx>,

    points: u8
}

const NUM_PLAYERS: u8 = 4;

fn main() {
    let mut board = generation::generate_board();
    let mut colors = random_colors();
    let mut players = vec![];

    for _ in 0..NUM_PLAYERS {
        let color = colors.pop().expect("Not enough colors for new player?");

        players.push( Player { color, hand: vec![], roads: vec![], settlements: vec![], points: 0 } );
    }
    
    println!("Players: {players:?}");

    players[(NUM_PLAYERS-1) as usize].points = 10;

    'gameloop: loop {
        for p in &players {
            if p.points >= 10 {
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