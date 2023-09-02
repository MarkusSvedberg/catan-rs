use std::{collections::HashMap, fmt::Debug};

use crate::{Player, NodeIdx};

pub type EdgeIdx = (NodeIdx, NodeIdx);

pub struct Edge {
    pub road: Option<Player>,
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

pub fn print_edges(edges: &mut HashMap<EdgeIdx, Edge>) {
    for_each_edge(edges, |e: &Edge| println!("{e:?}"))
}


pub fn for_each_edge(edges: &mut HashMap<EdgeIdx, Edge>, func: impl Fn(&Edge) -> ()) {
    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize]-1 {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x+1, y);
            
            func(edges.get(&(n1,n2)).expect("for_each_edge:could not find between nodes"));
        }
    }
    
    for y in 0u8..5 {
        for x in (0u8..xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x, y+1);
            
            func(edges.get(&(n1,n2)).expect("for_each_edge:could not find edge between nodes"));
            
        }
    }
}

pub fn generate_edges() -> HashMap<EdgeIdx, Edge> {
    let mut edges: HashMap<EdgeIdx, Edge> = HashMap::new();

    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize]-1 {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x+1, y);
            let index: EdgeIdx = (n1, n2);

            edges.insert(index, Edge { road: None, index, } );
        }
    }

    for y in 0u8..5 {
        for x in (0u8..xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x, y+1);
            let index: EdgeIdx = (n1, n2);

            if edges.insert(index, Edge { road: None, index } ).is_some() {
                panic!("Overwrote edge {n1:?}, {n2:?}");
            };
        }
    }

    edges
}