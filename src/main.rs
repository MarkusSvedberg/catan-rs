use std::{collections::HashMap, fmt::Debug};

mod face;
use face::{FaceIdx, Face, FaceMap};

mod node;
use node::{NodeIdx, Node, NodeMap};

mod edge;
use edge::{EdgeIdx, Edge, EdgeMap};

mod generation;
mod board;


#[derive(Debug, Clone, Copy)]
pub enum Player {
    Red,
    Blue,
    Orange,
    Black
}

fn main() {
    let mut board = generation::generate_board();

    dbg!(board);

}