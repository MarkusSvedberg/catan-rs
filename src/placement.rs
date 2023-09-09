use crate::edge::EdgeIdx;
use crate::face::FaceIdx;
use crate::input;

use crate::game::{Player, Game};
use crate::board::{Settlement, SettlementType, Board};
use crate::node::NodeIdx;

#[derive(Debug)]
pub enum PlacementError {
    Occupied,
    NotOwner,
    AlreadyCity,
    NoSettlement,
    InvalidEdge,
    TooClose,
    Quit,
}

pub fn place_road(player_id: usize, game: &mut Game) {
    loop {
        let res = try_place_road(&mut game.players[player_id], &mut game.board, None);
        if res.is_ok() {
            return;
        }
        match res {
            Err(PlacementError::Quit) => return,
            _ => (),
        }

        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

pub fn place_road_initial(player_id: usize, game: &mut Game, idx: NodeIdx) {
    loop {
        let res = try_place_road(&mut game.players[player_id], &mut game.board, Some(idx));
        if res.is_ok() {
            return;
        }
        match res {
            Err(PlacementError::Quit) => return,
            _ => (),
        }

        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_road(p: &mut Player, board: &mut Board, initial: Option<NodeIdx>) -> Result<(), PlacementError>{
    let n1 = {
        if initial.is_some() {
            initial.unwrap()

        } else {
            let msg = format!("{:?}, enter road location 1 as x,y: ", p.color);
            let node = input::parse_legal_optional(|i: &FaceIdx| board.faces.contains_key(i), &msg);
            match node {
                None => return Err(PlacementError::Quit),
                _ => (),
            }
            node.unwrap()
        }
    };

    let msg = format!("{:?}, enter road location 2 as x,y: ", p.color);
    let n2 = input::parse_legal_optional(|i: &FaceIdx| board.faces.contains_key(i), &msg);
    match n2 {
        None => return Err(PlacementError::Quit),
        _ => (),
    }
    let n2 = n2.unwrap();

    let Some(edge) = board.get_edge(n1, n2) else {
        return Err(PlacementError::InvalidEdge);
    };

    let mut owns_something = false;
    'outer: for n in [n1, n2] {
        let node = board.nodes.get(&n).unwrap();
        if let Some(s) = node.settlement.as_ref() {
            if s.player == p.color {
                owns_something = true;
                break 'outer;
            }
        }

        for other in &node.neighbours {
            let e: EdgeIdx = board.get_edge(n, *other).expect("no edge between neighbours?!");
            if let Some(player) = board.edges.get(&e).unwrap().road {
                if player == p.color {
                    owns_something = true;
                    break 'outer;
                }
            }
        }
    }
    if !owns_something {
        return Err(PlacementError::NotOwner)
    }
    
    let edge = board.edges.get_mut(&edge).unwrap();
    if edge.road.is_none() {
        edge.road = Some ( p.color );
        Ok(())
    } else {
        Err(PlacementError::Occupied)
    }
}

pub fn place_village_initial(player: &mut Player, board: &mut Board) -> NodeIdx {
    loop {
        let res = try_place_village(player, board, true);
        if res.is_ok() {
            return res.unwrap();
        }
        match res {
            Err(PlacementError::Quit) => println!("You have to place your initial villages"),
            _ =>  println!("Invalid Placement: {:?}, try again", res.err().unwrap()),
        }
    }
}

pub fn place_village(player_id: usize, game: &mut Game) -> NodeIdx {
    loop {
        let res = try_place_village(&mut game.players[player_id], &mut game.board, false);
        if res.is_ok() {
            return res.unwrap();
        }
        match res {
            Err(PlacementError::Quit) => return (0,0),
            _ => (),
        }

        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_village(p: &mut Player, board: &mut Board, initial: bool) -> Result<NodeIdx, PlacementError>{
    let msg = format!("{:?}, enter village location as x,y: ", p.color);
    let node = input::parse_legal_optional(|i: &FaceIdx| board.faces.contains_key(i), &msg);
    match node {
        None => return Err(PlacementError::Quit),
        _ => (),
    }
    let node = node.unwrap();

    let mut owns_something = false;
    for other in &board.nodes.get(&node).unwrap().neighbours {
        let e: EdgeIdx = board.get_edge(node, *other).expect("No neighbours?!");
        if let Some(player) = board.edges.get(&e).unwrap().road {
            if player == p.color {
                owns_something = true;
                break;
            }
        }
    }

    if !owns_something && !initial {
        return Err(PlacementError::NotOwner)
    }

    for other in &board.nodes.get(&node).unwrap().neighbours {
        if board.nodes.get(other).unwrap().settlement.is_some() {
            return Err(PlacementError::TooClose)
        }
    }

    let node = board.nodes.get_mut(&node).unwrap();
    if node.settlement.is_none() {
        node.settlement = Some( Settlement { settlement_type: SettlementType::Village, index: node.index, player: p.color } );

        p.settlements.push(node.index);
        Ok(node.index)
    } else {
        Err(PlacementError::Occupied)
    }
}

pub fn place_city(player_id: usize, game: &mut Game) {
    loop {
        let res = try_place_city(&mut game.players[player_id], &mut game.board);
        if res.is_ok() {
            return;
        }
        match res {
            Err(PlacementError::Quit) => return,
            _ => (),
        }

        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_city(p: &mut Player, board: &mut Board) -> Result<(), PlacementError>{
    let msg = format!("{:?}, enter city location as x,y: ", p.color);
    let node = input::
    parse_legal_optional(|i: &FaceIdx| board.faces.contains_key(i), &msg);
    match node {
        None => return Err(PlacementError::Quit),
        _ => (),
    }
    let nodeidx = node.unwrap();
    let node = board.nodes.get_mut(&nodeidx).unwrap();

    if let Some(s) = &mut node.settlement {
        if s.settlement_type == SettlementType::City {
            return Err(PlacementError::AlreadyCity)
        }

        if s.player != p.color {
            return Err(PlacementError::NotOwner)
        }

        s.settlement_type = SettlementType::City;  
        Ok(())          
    } else {
        return Err(PlacementError::NoSettlement)
    }
}

