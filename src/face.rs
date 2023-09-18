use std::{collections::HashMap, fmt::Debug};

use crate::board::Resource;
use crate::node::NodeIdx;

pub type FaceIdx = (u8, u8);
pub type FaceMap = HashMap<FaceIdx, Face>;

pub struct Face {
    pub resource_type: Option<Resource>,
    pub roll: u8,
    pub index: FaceIdx,
    pub bandit: bool,
    pub nodes: [NodeIdx; 6],
}

const NEIGHBORS_0: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, 1), (1, 1)];
const NEIGHBORS_1: [(i32, i32); 6] = [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, -1)];
const NEIGHBORS_2: [(i32, i32); 6] = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, 1), (-1, -1)];
const NEIGHBORS_3: [(i32, i32); 6] = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, 1), (1, -1)];
const NEIGHBORS_4: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (1, -1)];

impl Face {
    pub fn new(index: FaceIdx, roll: u8, resource_type: Option<Resource>, bandit: bool) -> Self {
        let mut nodes = [(0, 0); 6];
        let (x, y) = index;
        let is = x * 2;
        for (idx, i) in (is..=is + 2).enumerate() {
            let offset = if y <= 2 { 0 } else { 1i8 };
            nodes[idx] = ((i as i8 + offset) as u8, y);
        }

        for (idx, i) in (is..=is + 2).enumerate() {
            let offset = if y < 2 { 1 } else { 0 };
            nodes[idx + 3] = ((i as i8 + offset) as u8, y + 1);
        }

        Face {
            resource_type,
            roll,
            index,
            bandit,
            nodes,
        }
    }
}

pub fn neighbour(idx: FaceIdx, iter: impl IntoIterator<Item = FaceIdx>) -> bool {
    let neighbors = match idx.1 {
        0 => NEIGHBORS_0.iter(),
        1 => NEIGHBORS_1.iter(),
        2 => NEIGHBORS_2.iter(),
        3 => NEIGHBORS_3.iter(),
        4 => NEIGHBORS_4.iter(),
        _ => unreachable!("Face index too large"),
    };

    let high_values: Vec<FaceIdx> = iter.into_iter().collect();
    for (dx, dy) in neighbors {
        let n_idx = (idx.0 as i32 + dx, idx.1 as i32 + dy);
        if high_values.contains(&(n_idx.0 as u8, n_idx.1 as u8)) {
            return true;
        }
    }
    false
}

impl Debug for Face {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Face {:?}: {:2}-", self.index, self.roll)?;
        if let Some(res) = self.resource_type {
            write!(f, "{:6?}, ", res)?;
        } else {
            f.write_str("Desert, ")?;
        }

        if self.bandit {
            write!(f, "Bandit, ")?;
        }

        write!(f, "Nodes: {{")?;
        for (i, n) in self.nodes.iter().enumerate() {
            write!(f, "{n:?}")?;
            if i < self.nodes.len() - 1 {
                write!(f, ", ")?;
            }
        }
        writeln!(f, "}}")
    }
}

pub fn print_faces(faces: &HashMap<FaceIdx, Face>) {
    for_each_face(faces, |f: &Face| println!("{f:?}"));
}

pub fn for_each_face(faces: &HashMap<FaceIdx, Face>, func: impl Fn(&Face)) {
    let xs = [3, 4, 5, 4, 3];
    for y in 0..5u8 {
        for x in 0u8..xs[y as usize] {
            func(
                faces
                    .get(&(x, y))
                    .expect("for_each_face:could not find face at idx"),
            );
        }
    }
}
