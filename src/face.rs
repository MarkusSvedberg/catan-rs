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
