use crate::action::Action;
use crate::edge::EdgeIdx;
use crate::face::FaceIdx;
use crate::input;

use crate::board::{Board, Settlement, SettlementType};
use crate::game::{Game, Player};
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

pub fn place_initial_road(playerid: usize, game: &mut Game, initial: NodeIdx) {
    loop {
        let Err(e) = parse_place_road(&mut game.players[playerid], &mut game.board, Some(initial)) else {
            return;
        };

        println!("Invalid Placement: {:?}, try again", e);
    }
}

pub fn place_initial_village(playerid: usize, game: &mut Game) -> NodeIdx {
    loop {
        let res = try_place_village(&mut game.players[playerid], &mut game.board, true);
        if let Err(e) = res {
            println!("Invalid Placement: {:?}, try again", e);
        } else {
            return res.unwrap();
        }
    }
}

fn get_legal_node(msg: &str, p: &Player, board: &Board) -> Result<NodeIdx, PlacementError> {
    let msg = format!("{:?}, enter {} as x,y: ", p.color, msg);
    input::parse_legal_optional(|i: &FaceIdx| board.nodes.contains_key(i), &msg)
        .ok_or(PlacementError::Quit)
}

pub fn place(playerid: usize, game: &mut Game, a: Action) -> bool {
    let placer: fn(&mut Player, &mut Board) -> Result<(), PlacementError> = match a {
        Action::PlaceRoad => |p, b| parse_place_road(p, b, None),
        Action::PlaceVillage => |p, b| try_place_village(p, b, false).map(|_| ()),
        Action::PlaceCity => try_place_city,
        _ => unreachable!("trying to place something ?????"),
    };

    loop {
        let Err(e) = placer(&mut game.players[playerid], &mut game.board) else { return true };
        if let PlacementError::Quit = e {
            return false;
        }

        println!("Invalid Placement: {:?}, try again", e);
    }
}

fn parse_place_road(
    p: &mut Player,
    board: &mut Board,
    initial: Option<NodeIdx>,
) -> Result<(), PlacementError> {
    let n1 = {
        if let Some(pos) = initial {
            pos
        } else {
            get_legal_node("road location 1", p, board)?
        }
    };
    let n2: NodeIdx = get_legal_node("road location 2", p, board)?;

    let edgeidx: EdgeIdx = valid_road_spot(n1, n2, p, board)?;
    let edge = board.edges.get_mut(&edgeidx).unwrap();
    edge.road = Some(p.color);
    p.roads.push(edge.index);
    Ok(())
}

fn valid_road_spot(
    n1: NodeIdx,
    n2: NodeIdx,
    p: &Player,
    board: &Board,
) -> Result<EdgeIdx, PlacementError> {
    let edge: EdgeIdx = board.get_edge(n1, n2).ok_or(PlacementError::InvalidEdge)?;

    if !owns_something(n1, n2, p, board) {
        return Err(PlacementError::NotOwner);
    }

    if board.edges.get(&edge).unwrap().road.is_none() {
        Ok(edge)
    } else {
        Err(PlacementError::Occupied)
    }
}

fn valid_village_spot(
    node: NodeIdx,
    p: &Player,
    board: &Board,
    initial: bool,
) -> Result<NodeIdx, PlacementError> {
    if !owns_roads(node, p, board) && !initial {
        return Err(PlacementError::NotOwner);
    }

    for other in &board.nodes.get(&node).unwrap().neighbours {
        if board.nodes.get(other).unwrap().settlement.is_some() {
            return Err(PlacementError::TooClose);
        }
    }

    let node = board.nodes.get(&node).unwrap();
    if node.settlement.is_some() {
        Err(PlacementError::Occupied)
    } else {
        Ok(node.index)
    }
}

pub fn can_place_road(p: &Player, board: &Board) -> bool {
    board
        .edges
        .keys()
        .any(|(n1, n2)| valid_road_spot(*n1, *n2, p, board).is_ok())
}

pub fn can_place_village(p: &Player, board: &Board) -> bool {
    board
        .nodes
        .keys()
        .any(|node| valid_village_spot(*node, p, board, false).is_ok())
}

pub fn can_place_city(p: &Player, board: &Board) -> bool {
    for node in &p.settlements {
        let s = board
            .nodes
            .get(node)
            .expect("Player claimed illegal node?!")
            .settlement
            .as_ref();
        if s.is_some_and(|st| st.settlement_type == SettlementType::Village) {
            return true;
        }
    }
    false
}

fn try_place_village(
    p: &mut Player,
    board: &mut Board,
    initial: bool,
) -> Result<NodeIdx, PlacementError> {
    let node = valid_village_spot(
        get_legal_node("village location", p, board)?,
        p,
        board,
        initial,
    )?;

    let node = board.nodes.get_mut(&node).unwrap();

    node.settlement = Some(Settlement {
        settlement_type: SettlementType::Village,
        index: node.index,
        player: p.color,
    });

    p.settlements.push(node.index);

    if let Some(res) = node.harbor {
        p.harbors.insert(res);
    }

    Ok(node.index)
}

fn try_place_city(p: &mut Player, board: &mut Board) -> Result<(), PlacementError> {
    let nodeidx = get_legal_node("city location", p, board)?;

    let node = board.nodes.get_mut(&nodeidx).unwrap();

    let s = node
        .settlement
        .as_mut()
        .ok_or(PlacementError::NoSettlement)?;

    if s.settlement_type == SettlementType::City {
        return Err(PlacementError::AlreadyCity);
    }

    if s.player != p.color {
        return Err(PlacementError::NotOwner);
    }

    s.settlement_type = SettlementType::City;
    Ok(())
}

fn owns_something(n1: NodeIdx, n2: NodeIdx, p: &Player, board: &Board) -> bool {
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

fn owns_roads(node: NodeIdx, p: &Player, board: &Board) -> bool {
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
