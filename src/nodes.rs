use std::{collections::HashMap, fmt::Debug};

use crate::Settlement;

pub type NodeIdx = (u8, u8);


pub struct Node {
    pub settlement: Option<Settlement>,
    pub index: NodeIdx,
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node {:?}: ", self.index)?;
        match self.settlement {
            Some(Settlement::Village(p)) => write!(f, "{:6?} village", p),
            Some(Settlement::City(p)) => write!(f, "{:6?} city", p),
            None => write!(f, ""),
        }
    }
}

pub fn print_nodes(nodes: &mut HashMap<NodeIdx, Node>) {
    for_each_node(nodes, |n: &Node| println!("{n:?}"));
}

pub fn generate_nodes() -> HashMap<NodeIdx, Node> {
    let mut nodes: HashMap<NodeIdx, Node> = HashMap::new();

    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] {
            let index: NodeIdx = (x,y);
            nodes.insert(index, Node { settlement: None, index } );
        }
    }

    nodes
}

pub fn for_each_node(nodes: &mut HashMap<NodeIdx, Node>, func: impl Fn(&Node) -> ()) {
    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] {
            func(nodes.get(&(x,y)).expect("for_each_node:could not find node at idx"));
        }
    }
}