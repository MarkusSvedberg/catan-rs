use std::collections::HashSet;
use std::{collections::HashMap, fmt::Debug};

use crate::board::{HarborResource, Settlement, SettlementType};

pub type NodeIdx = (u8, u8);
pub type NodeMap = HashMap<NodeIdx, Node>;

pub struct Node {
    pub settlement: Option<Settlement>,
    pub harbor: Option<HarborResource>,
    pub index: NodeIdx,
    pub neighbours: HashSet<NodeIdx>,
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node {:?}: ", self.index)?;
        if let Some(s) = &self.settlement {
            let p = s.player;

            match s.settlement_type {
                SettlementType::Village => write!(f, "{:6?} village. ", p)?,
                SettlementType::City => write!(f, "{:6?} city. ", p)?,
            }
        }

        write!(f, "Neighbours: {{")?;

        let len = self.neighbours.len();
        for (i, n) in self.neighbours.iter().enumerate() {
            write!(f, "{:?}", *n)?;
            if i != len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "}}")?;

        if let Some(res) = self.harbor {
            match res {
                HarborResource::Wildcard => write!(f, ", Wildcard port"),
                HarborResource::Resource(r) => write!(f, ", {r:?} port"),
            }
        } else {
            write!(f, "")
        }
    }
}

pub fn print_nodes(nodes: &HashMap<NodeIdx, Node>) {
    for_each_node(nodes, |n: &Node| println!("{n:?}"));
}

pub fn for_each_node(nodes: &HashMap<NodeIdx, Node>, func: impl Fn(&Node)) {
    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] {
            func(
                nodes
                    .get(&(x, y))
                    .expect("for_each_node:could not find node at idx"),
            );
        }
    }
}
