use crate::Player;
use crate::board::{Settlement, SettlementType, Board};
use crate::input;

#[derive(Debug)]
pub enum IllegalPlacementError {
    Occupied,
    NotOwner,
    AlreadyCity,
    NoSettlement,
}

pub fn place_village(player: &mut Player, board: &mut Board) {
    let mut res = try_place_village(player, board);
    while res.is_err() {
        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
        res = try_place_village(player, board);
    }
}

fn try_place_village(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input(p, "Enter village location", &mut board.nodes);
    if node.settlement.is_none() {
        node.settlement = Some( Settlement { settlement_type: SettlementType::Village, index: node.index, player: p.color } );

        p.settlements.push(node.index);
        Ok(())
    } else {
        Err(IllegalPlacementError::Occupied)
    }
}

pub fn place_city(player: &mut Player, board: &mut Board) {
    let mut res = try_place_city(player, board);
    while res.is_err() {
        println!("Invalid Placement: {:?}, try again", res.err().unwrap());
        res = try_place_city(player, board);
    }
}

fn try_place_city(p: &mut Player, board: &mut Board) -> Result<(), IllegalPlacementError>{
    let node = input::get_valid_input(p, "Enter city location", &mut board.nodes);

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