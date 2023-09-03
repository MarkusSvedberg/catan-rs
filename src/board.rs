use std::fmt::Debug;

use crate::game::PlayerColor;
use crate::face::{FaceMap, print_faces};
use crate::node::{NodeMap, print_nodes, NodeIdx};
use crate::edge::{EdgeMap, print_edges};

#[derive(Debug, PartialEq, Eq)]
pub struct Settlement {
    pub settlement_type: SettlementType,
    pub index: NodeIdx,
    pub player: PlayerColor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettlementType{
    Village,
    City
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Wood,
    Brick,
    Sheep,
    Ore,
    Wheat
}

impl TryFrom<usize> for Resource {
    fn try_from(x: usize) -> Result<Self, Self::Error> {
        match x {
            x if x == Resource::Wood as usize => Ok(Resource::Wood),
            x if x == Resource::Brick as usize => Ok(Resource::Brick),
            x if x == Resource::Sheep as usize => Ok(Resource::Sheep),
            x if x == Resource::Ore as usize => Ok(Resource::Ore),
            x if x == Resource::Wheat as usize => Ok(Resource::Wheat),

            _ => Err(()),
        }
    }

    type Error = ();
}

#[derive(Clone, Copy)]
pub enum HarborResource {
    Resource(Resource),
    Wildcard,
}

pub struct Board {
    pub faces: FaceMap,
    pub nodes: NodeMap, 
    pub edges: EdgeMap,
    pub roll: (u8, u8),
}

impl Debug for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Board: {{")?;
        print_faces(&self.faces);
        print_nodes(&self.nodes);
        print_edges(&self.edges);
        write!(f, "}}")
    }
}