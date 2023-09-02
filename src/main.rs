use std::{collections::HashMap, fmt::Debug};

mod faces;
use faces::{FaceIdx, Face};

mod nodes;
use nodes::{NodeIdx, Node};

mod edges;
use edges::{EdgeIdx, Edge};


#[derive(Debug, Clone, Copy)]
pub enum Resource {
    Wood,
    Brick,
    Sheep,
    Ore,
    Wheat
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

fn main() {
    let mut faces: HashMap<FaceIdx, Face> = faces::generate_tiles();
    let mut nodes: HashMap<NodeIdx, Node> = nodes::generate_nodes();
    let mut edges: HashMap<EdgeIdx, Edge> = edges::generate_edges();

    faces::print_tiles(&mut faces);
    nodes::print_nodes(&mut nodes);
    edges::print_edges(&mut edges);

}