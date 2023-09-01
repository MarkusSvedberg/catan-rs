use std::{collections::HashMap, fmt::Debug};

type FaceIdx = (u8, u8);
type NodeIdx = (u8, u8);
type EdgeIdx = (NodeIdx, NodeIdx);

#[derive(Debug, Clone, Copy)]
enum Resource {
    Wood,
    Brick,
    Sheep,
    Ore,
    Wheat
}

enum Player {
    Red,
    Blue,
    Orange,
    Black
}

struct Face {
    resource_type: Option<Resource>,
    roll: u8,
    index: FaceIdx,
}

impl Debug for Face {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Face ")?;
        write!(f, "{:?}", self.index)?;
        f.write_str(": ")?;
        write!(f, "{:2}-", self.roll)?;
        if let Some(res) = self.resource_type {
            write!(f, "{:6?}", res)
        } else {
            f.write_str("Desert")
        }
    }
}

struct Edge {
    road: Option<Player>,
    index: EdgeIdx,
}

struct Node {
    settlement: Option<(Player, u8)>,
    index: NodeIdx,
}

fn main() {
    let mut faces: HashMap<FaceIdx, Face> = HashMap::new();
    let mut tiles = random_tiles();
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

    for_each_tile(&mut faces, |f| println!("{f:?}"));

}

fn for_each_tile(faces: &mut HashMap<FaceIdx, Face>, func: impl Fn(&Face) -> ()) -> () {
    let xs = [3, 4, 5, 4, 3];
    for y in 0..5u8 {
        for x in 0u8..xs[y as usize] {
            func(faces.get(&(x,y)).expect("for_each_tile:could not find tile at idx"));
        }
    }
}

fn random_tiles() -> Vec<Option<Resource>> {
    let woods = vec![Some(Resource::Wood); 4];
    let bricks = vec![Some(Resource::Brick); 3];
    let sheep = vec![Some(Resource::Sheep); 4];
    let ores = vec![Some(Resource::Ore); 3];
    let wheats = vec![Some(Resource::Wheat); 4];
    
    let mut tiles = vec![None];
    tiles.extend(woods);
    tiles.extend(bricks);
    tiles.extend(sheep);
    tiles.extend(ores);
    tiles.extend(wheats);
    
    use rand::seq::SliceRandom;
    tiles.shuffle(&mut rand::thread_rng());

    tiles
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