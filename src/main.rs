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

impl Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Board: {{")?;
        face::print_faces(&self.faces);
        node::print_nodes(&self.nodes);
        edge::print_edges(&self.edges);
        write!(f, "}}")
    }
}

fn main() {
    let mut board = generation::generate_board();

    dbg!(board);

}