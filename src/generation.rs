use std::collections::{HashMap, HashSet};

use crate::board::{Board, HarborResource, Resource};
use crate::edge::{Edge, EdgeIdx, EdgeMap};
use crate::face::{Face, FaceIdx, FaceMap};
use crate::game::{Bank, Card, Player, PlayerColor};
use crate::node::{Node, NodeIdx, NodeMap};
use strum::IntoEnumIterator;

pub const HARBOR_LOCATIONS: [EdgeIdx; 9] = [
    ((0, 0), (1, 0)),
    ((3, 0), (4, 0)),
    ((7, 1), (8, 1)),
    ((10, 2), (10, 3)),
    ((7, 4), (8, 4)),
    ((3, 5), (4, 5)),
    ((0, 5), (1, 5)),
    ((1, 3), (0, 4)),
    ((0, 1), (1, 2)),
];

pub fn generate_board() -> Board {
    let (faces, knight_pos) = generate_faces();
    let edges: EdgeMap = generate_edges();
    let mut nodes: NodeMap = generate_nodes();

    // Populate neighbouring nodes
    for e in &edges {
        let (n1, n2) = e.0;
        if !nodes
            .get_mut(n1)
            .expect("Edge from undefined node 1")
            .neighbours
            .insert(*n2)
        {
            panic!("Added same neighbour: {n2:?} to node {n1:?} twice");
        }
        if !nodes
            .get_mut(n2)
            .expect("Edge from undefined node 2")
            .neighbours
            .insert(*n1)
        {
            panic!("Added same neighbour: {n1:?} to node {n2:?} twice");
        }
    }

    // Add harbors
    let mut harbors = random_harbors();

    for (n1, n2) in &HARBOR_LOCATIONS {
        let h = harbors.pop().expect("Not enough harbors?!");

        nodes
            .get_mut(n1)
            .expect("No node at harbor location 1")
            .harbor = Some(h);
        nodes
            .get_mut(n2)
            .expect("No node at harbor location 2")
            .harbor = Some(h);
    }

    Board {
        faces,
        nodes,
        edges,
        roll: (6, 6),
        knight_pos,
    }
}

fn generate_edges() -> EdgeMap {
    let mut edges: EdgeMap = HashMap::new();

    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] - 1 {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x + 1, y);
            let index: EdgeIdx = (n1, n2);

            edges.insert(index, Edge { road: None, index });
        }
    }

    for y in 0u8..2 {
        for x in (1u8..=xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x - 1, y);
            let n2: NodeIdx = (x, y + 1);
            let index: EdgeIdx = (n1, n2);

            if edges.insert(index, Edge { road: None, index }).is_some() {
                panic!("Overwrote edge {n1:?}, {n2:?}");
            };
        }
    }

    {
        let y = 2;
        for x in (0u8..xs[y as usize]).step_by(2) {
            let n1: NodeIdx = (x, y);
            let n2: NodeIdx = (x, y + 1);
            let index: EdgeIdx = (n1, n2);

            if edges.insert(index, Edge { road: None, index }).is_some() {
                panic!("Overwrote edge {n1:?}, {n2:?}");
            };
        }
    }

    for y in 3u8..5 {
        for x in (0u8..xs[y as usize + 1]).step_by(2) {
            let n1: NodeIdx = (x + 1, y);
            let n2: NodeIdx = (x, y + 1);
            let index: EdgeIdx = (n1, n2);

            if edges.insert(index, Edge { road: None, index }).is_some() {
                panic!("Overwrote edge {n1:?}, {n2:?}");
            };
        }
    }

    edges
}

fn generate_nodes() -> NodeMap {
    let mut nodes: NodeMap = HashMap::new();

    let xs = [7, 9, 11, 11, 9, 7];
    for y in 0u8..6 {
        for x in 0u8..xs[y as usize] {
            let index: NodeIdx = (x, y);
            nodes.insert(
                index,
                Node {
                    settlement: None,
                    index,
                    harbor: None,
                    neighbours: HashSet::new(),
                },
            );
        }
    }

    nodes
}

fn generate_faces() -> (FaceMap, FaceIdx) {
    let mut faces: FaceMap = HashMap::new();
    let mut tiles = random_faces();
    let mut values = dice_values();
    let mut knight_pos: FaceIdx = (0, 0);

    let xs = [3, 4, 5, 4, 3];
    for y in 0..5u8 {
        for x in 0u8..xs[y as usize] {
            let resource_type = tiles.pop().expect("Ran out of tiles?!");
            let index: FaceIdx = (x, y);

            //TODO: ensure 8,6 are not adjacent
            let roll: u8;
            let mut bandit = false;
            if resource_type.is_some() {
                roll = values.pop().expect("Ran out of numbers?");
            } else {
                roll = 7;
                bandit = true;
                knight_pos = index;
            }

            let mut nodes = [(0, 0); 6];
            let is = x * 2;
            for (idx, i) in (is..=is + 2).enumerate() {
                let offset = if y <= 2 { 0 } else { 1i8 };
                nodes[idx] = ((i as i8 + offset) as u8, y);
            }

            for (idx, i) in (is..=is + 2).enumerate() {
                let offset = if y < 2 { 1 } else { 0 };
                nodes[idx + 3] = ((i as i8 + offset) as u8, y + 1);
            }

            faces.insert(
                index,
                Face {
                    resource_type,
                    roll,
                    index,
                    bandit,
                    nodes,
                },
            );
        }
    }

    (faces, knight_pos)
}

pub fn generate_players(num_players: usize) -> Vec<Player> {
    let mut colors = random_colors();
    let mut players = vec![];
    for id in 0..num_players {
        let color = colors.pop().expect("Not enough colors for new player?");

        players.push(Player {
            id,
            color,
            hand: [0; 5],
            roads: vec![],
            cards: vec![],
            settlements: vec![],
            knights: 0,
        });
    }

    players
}

pub fn generate_bank() -> Bank {
    let resources = [19; 5];
    let cards = random_cards();

    Bank { resources, cards }
}

fn random_cards() -> Vec<Card> {
    let knights = vec![Card::Knight; 14];
    let vps = vec![Card::Point; 5];
    let rest = vec![
        Card::Monopoly,
        Card::Monopoly,
        Card::RoadBuiling,
        Card::RoadBuiling,
        Card::YearOfPlenty,
        Card::YearOfPlenty,
    ];

    let mut cards = vec![];
    cards.extend(knights);
    cards.extend(vps);
    cards.extend(rest);

    use rand::seq::SliceRandom;
    cards.shuffle(&mut rand::thread_rng());

    cards
}

fn random_harbors() -> Vec<HarborResource> {
    let mut harbors = vec![HarborResource::Wildcard; 4];
    harbors.push(HarborResource::Resource(Resource::Wood));
    harbors.push(HarborResource::Resource(Resource::Brick));
    harbors.push(HarborResource::Resource(Resource::Sheep));
    harbors.push(HarborResource::Resource(Resource::Ore));
    harbors.push(HarborResource::Resource(Resource::Wheat));

    use rand::seq::SliceRandom;
    harbors.shuffle(&mut rand::thread_rng());

    harbors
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

fn random_colors() -> Vec<PlayerColor> {
    let mut colors: Vec<_> = PlayerColor::iter().collect();
    use rand::seq::SliceRandom;
    colors.shuffle(&mut rand::thread_rng());
    colors
}
