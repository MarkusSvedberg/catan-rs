use crate::input;

use crate::game::Player;
use crate::board::{Settlement, SettlementType, Board};

#[derive(Debug)]
pub enum IllegalPlacementError {
    Occupied,
    NotOwner,
    AlreadyCity,
    NoSettlement,
    InvalidEdge,
}

pub fn place_road(player: &mut Player, board: &mut Board) {
    loop {
        let res = try_place_road(player, board);
        if res.is_ok() {
            return;
        }
        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_road(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let n1 = input::get_valid_input_pos(p, "Enter road location 1", &mut board.nodes).index;
    let n2 = input::get_valid_input_pos(p, "Enter road location 2", &mut board.nodes).index;

    let edge = {
        let e1 =  board.edges.get_mut(&(n1, n2));
        if e1.is_some(){
            e1.unwrap()
        } else {
            let e2 = board.edges.get_mut(&(n2, n1));
            if e2.is_some() {
                e2.unwrap()
            } else {
                return Err(IllegalPlacementError::InvalidEdge);
            }
        }
    };
    
    if edge.road.is_none() {
        edge.road = Some ( p.color );
        Ok(())
    } else {
        Err(IllegalPlacementError::Occupied)
    }
}

pub fn place_village(player: &mut Player, board: &mut Board) {
    loop {
        let res = try_place_village(player, board);
        if res.is_ok() {
            return;
        }
        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_village(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input_pos(p, "Enter village location", &mut board.nodes);
    if node.settlement.is_none() {
        node.settlement = Some( Settlement { settlement_type: SettlementType::Village, index: node.index, player: p.color } );

        p.settlements.push(node.index);
        Ok(())
    } else {
        Err(IllegalPlacementError::Occupied)
    }
}

pub fn place_city(player: &mut Player, board: &mut Board) {
    loop {
        let res = try_place_city(player, board);
        if res.is_ok() {
            return;
        }
        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
    }
}

fn try_place_city(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input_pos(p, "Enter city location", &mut board.nodes);

    if let Some(s) = &mut node.settlement {
        if s.settlement_type == SettlementType::City {
            return Err(IllegalPlacementError::AlreadyCity)
        }

        if s.player != p.color {
            return Err(IllegalPlacementError::NotOwner)
        }

        s.settlement_type = SettlementType::City;  
        Ok(())          
    } else {
        return Err(IllegalPlacementError::NoSettlement)
    }
}