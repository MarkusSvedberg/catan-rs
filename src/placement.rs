use crate::action::Action;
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

pub fn place_initial(playerid: usize, game: &mut Game, a: Action, initial: Option<NodeIdx>) -> Option<NodeIdx>{
    loop {
        if a == Action::PlaceRoad {
            if let Err(e) = try_place_road(&mut game.players[playerid], &mut game.board, initial) {
                println!("Invalid Placement: {:?}, try again", e);
            } else {
                return None;
            }
        } else if a == Action::PlaceVillage {
            let res = try_place_village(&mut game.players[playerid], &mut game.board, true);
            if let Err(e) = res {
                println!("Invalid Placement: {:?}, try again", e);
            } else {
                return res.ok();
            }
        } else {
            unreachable!()
        }
    }
}

pub fn place(playerid: usize, game: &mut Game, a: Action) -> bool {
    let placer: fn(&mut Player, &mut Board) -> Result<(), PlacementError> = match a {
        Action::PlaceRoad => |p, b| try_place_road(p, b, None),
        Action::PlaceVillage => |p, b| { 
            let Err(e) = try_place_village(p, b, false) else {
                return Ok(())
            };
            return Err(e);
        },
        Action::PlaceCity => try_place_city,
        _ => unreachable!("trying to place something ?????"),
    };

    loop {
        let Err(e) = placer(&mut game.players[playerid], &mut game.board) else { return true };
        match e {
            PlacementError::Quit => return false,
            _ => (),
        }

        println!("Invalid Placement: {:?}, try again", e);
    }
}

fn try_place_road(p: &mut Player, board: &mut Board, initial: Option<NodeIdx>) -> Result<(), PlacementError>{
    let n1 = {
        if initial.is_some() {
            initial.unwrap()
        } else {
            let msg = format!("{:?}, enter road location 1 as x,y: ", p.color);
            let Some(node) = input::parse_legal_optional(|i: &FaceIdx| board.nodes.contains_key(i), &msg) else {
                return Err(PlacementError::Quit)
            }; 
            node
        }
    };

    let msg = format!("{:?}, enter road location 2 as x,y: ", p.color);
    let Some(n2) = input::parse_legal_optional(|i: &FaceIdx| board.nodes.contains_key(i), &msg) else {
        return Err(PlacementError::Quit)
    };

    let Some(edge) = board.get_edge(n1, n2) else {
        return Err(PlacementError::InvalidEdge);
    };

    if !owns_something(n1, n2, p, board) {
        return Err(PlacementError::NotOwner)
    }
    
    let edge = board.edges.get_mut(&edge).unwrap();
    if edge.road.is_none() {
        edge.road = Some ( p.color );
        p.roads.push( edge.index );
        Ok(())
    } else {
        Err(PlacementError::Occupied)
    }
}

fn try_place_village(p: &mut Player, board: &mut Board, initial: bool) -> Result<NodeIdx, PlacementError>{
    let msg = format!("{:?}, enter village location as x,y: ", p.color);
    let Some(node) = input::parse_legal_optional(|i: &FaceIdx| board.nodes.contains_key(i), &msg) else {
        return Err(PlacementError::Quit);
    };

    if !owns_roads(node, p, board) && !initial {
        return Err(PlacementError::NotOwner)
    }

    for other in &board.nodes.get(&node).unwrap().neighbours {
        if board.nodes.get(other).unwrap().settlement.is_some() {
            return Err(PlacementError::TooClose)
        }
    }

    let node = board.nodes.get_mut(&node).unwrap();
    if node.settlement.is_none() {
        node.settlement = Some( Settlement { settlement_type: SettlementType::Village, 
                                             index: node.index, 
                                             player: p.color 
                                            } );

        p.settlements.push(node.index);
        Ok(node.index)
    } else {
        Err(PlacementError::Occupied)
    }
}

fn try_place_city(p: &mut Player, board: &mut Board) -> Result<(), PlacementError>{
    let msg = format!("{:?}, enter city location as x,y: ", p.color);
    let Some(nodeidx) = input::parse_legal_optional(|i: &FaceIdx| board.nodes.contains_key(i), &msg) else {
        return Err(PlacementError::Quit)
    };
    let node = board.nodes.get_mut(&nodeidx).unwrap();

    let Some(s) = &mut node.settlement else {
        return Err(PlacementError::NoSettlement)
    };

    if s.settlement_type == SettlementType::City {
        return Err(PlacementError::AlreadyCity)
    }

    if s.player != p.color {
        return Err(PlacementError::NotOwner)
    }

    s.settlement_type = SettlementType::City;  
    Ok(())          
}

fn owns_something(n1: NodeIdx, n2: NodeIdx, p: &mut Player, board: &mut Board) -> bool {
    for n in [n1, n2] {
        let node = board.nodes.get(&n).unwrap();
        if let Some(s) = node.settlement.as_ref() {
            if s.player == p.color {
                return true;
            }
        }

        if owns_roads(n, p, board) {
            return true;
        }
    }
    false
}

fn owns_roads(node: NodeIdx, p: &mut Player, board: &mut Board) -> bool {
    for other in &board.nodes.get(&node).unwrap().neighbours {
        let e: EdgeIdx = board.get_edge(node, *other).expect("No neighbours?!");
        if let Some(player) = board.edges.get(&e).unwrap().road {
            if player == p.color {
                return true;
            }
        }
    }
    false
}

