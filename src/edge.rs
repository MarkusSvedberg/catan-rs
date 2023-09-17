use std::{collections::HashMap, fmt::Debug};

use crate::game::PlayerColor;
use crate::node::NodeIdx;

pub type EdgeIdx = (NodeIdx, NodeIdx);
pub type EdgeMap = HashMap<EdgeIdx, Edge>;

pub struct Edge {
    pub road: Option<PlayerColor>,
    pub index: EdgeIdx,
}

impl Debug for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Edge {:2?} <-> {:2?}: ", self.index.0, self.index.1)?;
        match self.road {
            Some(p) => write!(f, "{:?} road", p),
            None => write!(f, ""),
        }
    }
}

pub fn print_edges(edges: &HashMap<EdgeIdx, Edge>) {
    for_each_edge(edges, |e: &Edge| println!("{e:?}"))
}

pub fn for_each_edge(edges: &HashMap<EdgeIdx, Edge>, func: impl Fn(&Edge)) {
    let xs = [7, 9, 11, 11, 9, 7];

    // Horizontal edges
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] - 1 {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x + 1, y);
            func(
                edges
                    .get(&(n1, n2))
                    .expect("for_each_edge:could not find edge between nodes"),
            );
        }
    }

    // Vertical edges
    for y in 0u8..2 {
        for x in (1u8..=xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x - 1, y);
            let n2: NodeIdx = (x, y + 1);
            func(
                edges
                    .get(&(n1, n2))
                    .expect("for_each_edge:could not find edge between nodes"),
            );
        }
    }

    {
        let y = 2;
        for x in (0u8..xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x, y + 1);
            func(
                edges
                    .get(&(n1, n2))
                    .expect("for_each_edge:could not find edge between nodes"),
            );
        }
    }

    for y in 3u8..5 {
        for x in (0u8..xs[y as usize + 1]).step_by(2) {
            let n1: NodeIdx = (x + 1, y);
            let n2: NodeIdx = (x, y + 1);
            func(
                edges
                    .get(&(n1, n2))
                    .expect("for_each_edge:could not find edge between nodes"),
            );
        }
    }
}
