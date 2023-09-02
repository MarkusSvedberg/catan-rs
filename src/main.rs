use std::{collections::HashMap, fmt::Debug};

mod face;
use face::{FaceIdx, Face, FaceMap};

mod node;
use node::{NodeIdx, Node, NodeMap};

mod edge;
use edge::{EdgeIdx, Edge, EdgeMap};

mod generation;

#[derive(Debug, Clone, Copy)]
pub enum Resource {
    Wood,
    Brick,
    Sheep,
    Ore,
    Wheat
}

#[derive(Clone, Copy)]
pub enum HarborResource {
    Resource(crate::Resource),
    Wildcard,
}

#[derive(Debug, Clone, Copy)]
pub enum Player {
    Red,
    Blue,
    Orange,
    Black
}

#[derive(Debug, Clone, Copy)]
pub enum Settlement {
    Village(Player),
    City(Player)
}

pub struct Board {
    faces: FaceMap,
    nodes: NodeMap, 
    edges: EdgeMap,
}

fn main() {
    let mut board = generation::generate_board();

    face::print_faces(&mut board.faces);
    node::print_nodes(&mut board.nodes);
    edge::print_edges(&mut board.edges);

}