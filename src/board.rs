use std::fmt::Debug;

use strum::EnumIter;

use crate::game::PlayerColor;
use crate::face::{FaceMap, print_faces, FaceIdx};
use crate::node::{NodeMap, print_nodes, NodeIdx};
use crate::edge::{EdgeMap, print_edges, EdgeIdx};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter, Hash)]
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
    pub knight_pos: FaceIdx,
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

impl Board {
    pub fn get_edge(&self, n1: NodeIdx, n2: NodeIdx) -> Option<EdgeIdx> {
        let e1 = self.edges.get(&(n1, n2));
        if e1.is_some(){
            Some(e1.unwrap().index)

        } else {
            let e2 = self.edges.get(&(n2, n1));
            if e2.is_some() {
                Some(e2.unwrap().index)

            } else {
                None
            }
        }
    
    }
}

