use std::{collections::HashMap, fmt::Debug};

mod faces;
use faces::{FaceIdx, Face, FaceMap};

mod nodes;
use nodes::{NodeIdx, Node, NodeMap};

mod edges;
use edges::{EdgeIdx, Edge, EdgeMap};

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

    faces::print_faces(&mut board.faces);
    nodes::print_nodes(&mut board.nodes);
    edges::print_edges(&mut board.edges);

}