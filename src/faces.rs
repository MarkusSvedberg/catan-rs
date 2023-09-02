use std::{collections::HashMap, fmt::Debug};

use crate::Resource;

pub type FaceIdx = (u8, u8);

pub struct Face {
    pub resource_type: Option<Resource>,
    pub roll: u8,
    pub index: FaceIdx,
}

impl Debug for Face {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Face {:?}:{:2}-", self.index, self.roll)?;
        if let Some(res) = self.resource_type {
            write!(f, "{:6?}", res)
        } else {
            f.write_str("Desert")
        }
    }
}

pub fn generate_faces() -> HashMap<FaceIdx, Face> {
    let mut faces: HashMap<FaceIdx, Face> = HashMap::new();
    let mut tiles = random_faces();
    let mut values = dice_values();

    let xs = [3, 4, 5, 4, 3];
    for y in 0..5u8 {
        for x in 0u8..xs[y as usize] {
            let resource_type = tiles.pop().expect("Ran out of tiles?!");
            let index: FaceIdx = (x, y);                
            
            let roll: u8;
            if resource_type.is_some() {
                roll = values.pop().expect("Ran out of numbers?");
            } else {
                roll = 7;
            }

            faces.insert(index, Face { resource_type, roll, index });
        }
    }

    faces
}

pub fn print_faces(faces: &mut HashMap<FaceIdx, Face>) {
    for_each_face(faces, |f: &Face| println!("{f:?}"));
}

pub fn for_each_face(faces: &mut HashMap<FaceIdx, Face>, func: impl Fn(&Face) -> ()) -> () {
    let xs = [3, 4, 5, 4, 3];
    for y in 0..5u8 {
        for x in 0u8..xs[y as usize] {
            func(faces.get(&(x,y)).expect("for_each_tile:could not find tile at idx"));
        }
    }
}

fn random_faces() -> Vec<Option<Resource>> {
    let woods = vec![Some(Resource::Wood); 4];
    let bricks = vec![Some(Resource::Brick); 3];
    let sheep = vec![Some(Resource::Sheep); 4];
    let ores = vec![Some(Resource::Ore); 3];
    let wheats = vec![Some(Resource::Wheat); 4];
    
    let mut faces = vec![None];
    faces.extend(woods);
    faces.extend(bricks);
    faces.extend(sheep);
    faces.extend(ores);
    faces.extend(wheats);
    
    use rand::seq::SliceRandom;
    faces.shuffle(&mut rand::thread_rng());

    faces
}

fn dice_values() -> Vec<u8> {
    let mut values = vec![];

    for i in 2u8..=12 {
        if i == 7 {
            continue;
        } 

        values.push(i);

        if i != 2 && i != 12 {
            values.push(i);
        }
    }

    use rand::seq::SliceRandom;
    values.shuffle(&mut rand::thread_rng());

    values
}