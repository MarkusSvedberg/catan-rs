use std::{io::{self, Write}, collections::HashMap};
use strum::{EnumIter, IntoEnumIterator};

use crate::board::{Board, SettlementType, Resource};
use crate::game::Player;

#[derive(Debug, EnumIter, PartialEq, Eq)]
pub enum Action {
    PlaceRoad,
    PlaceVillage,
    PlaceCity,
    BuyCard,
    PlayCard,
    PlayerTrade,
    BankTrade,
    EndTurn,
} 

pub fn get_valid_action(player: &mut Player, board: &Board) -> Action {
    loop {
        let a = get_action(player);
        match a {
            Action::EndTurn => return a,
            Action::PlaceVillage => {
                let req = [1, 1, 1, 0, 1];
                if !check_materials(player, &req) {
                    continue;
                }

                remove_materials(player, &req);
                return a;
            },
            Action::PlaceCity => {
                let req = [0, 0, 0, 3, 2];
                if !check_materials(player, &req) {
                    continue;
                }
                for node in &player.settlements {
                    let s = board.nodes.get(&node).expect("Player claimed illegal node?!").settlement.as_ref();
                    if !s.is_some_and(|st| st.settlement_type == SettlementType::Village) {
                        continue;
                        
                    }
                    // actually removes materials before we choose the location
                    remove_materials(player, &req);
                    return a;
                }
                println!("Illegal action, no villages to upgrade!\n");
            }
            Action::PlaceRoad => {
                let req = [1, 1, 0, 0, 0];
                if !check_materials(&player, &req) {
                    continue;
                }
                remove_materials(player, &req);
                return a;
            }

            _ => unimplemented!() // Do nothing and loop
         }
    }
}

pub fn get_action(player: &Player) -> Action {
    loop {
        let res = read_input_action(player);
        if let Ok(a) = res {
            return a;
        }
        println!("Unrecognized option, try again.");
    }
}

fn check_materials(player: &Player, requirement: &[u8; 5]) -> bool {
    let mut enough = true;
    for i in 0..5 {
        let has = player.hand[i] >= requirement[i];
        enough &= has;
        if !has {
            println!("Necessary materials missing: {} {:?}", requirement[i]-player.hand[i], Resource::try_from(i).unwrap())
        }
    }
    enough
}

fn remove_materials(player: &mut Player, requirement: &[u8; 5]) {
    for i in 0..5 {
        player.hand[i] -= requirement[i];
    }
}

fn read_input_action(player: &Player) -> Result<Action, InputError> {
    let mut buffer = String::new();

    print!("\n{:?}, enter your action. Hand: ", player.color);
    for i in 0..5 {
        if player.hand[i] > 0 {
            print!("{} {:?}", player.hand[i], Resource::try_from(i).unwrap());
            if i != 4 {
                print!(", ");
            }
        }
    }
    println!();
    
    for (i,a) in Action::iter().enumerate() {
        println!("{}: {a:?}", i+1);
    }

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;


    let num = buffer.trim().parse::<u8>().map_err(InputError::Parse)?;

    for (i,a) in Action::iter().enumerate() {
        if i+1 == num as usize {
            return Ok(a);
        }
    }

    Err(InputError::BadNum)

}

#[derive(Debug)]
pub enum InputError {
    Back,
    BadNum,
    NumArgs,
    Io(io::Error),
    Parse(std::num::ParseIntError),
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            InputError::Back => write!(f, "Player quit option"),
            InputError::BadNum => write!(f, "Unrecognized option entered"),
            InputError::NumArgs => write!(f, "Wrong number of arguments"),
            InputError::Io(ref err) => write!(f, "IO error: {}", err),
            InputError::Parse(ref err) => write!(f, "Parse error: {}", err),
        }
    }
}

impl std::error::Error for InputError {
    fn cause(&self) -> Option<&dyn std::error::Error> {
        match *self {
            InputError::Back => None,
            InputError::BadNum => None,
            InputError::NumArgs => None,
            InputError::Io(ref err) => Some(err),
            InputError::Parse(ref err) => Some(err),
        }
    }
}

pub fn get_valid_input_pos<'a, T>(player: &Player, msg: &str, map: &'a mut HashMap<(u8, u8), T>) -> Option<&'a mut T>{
    loop {
        let pos = get_input_pos(player, msg);
        if pos == None {
            return None
        } 
        let pos = pos.unwrap();

        let res = map.get(&pos);
        if res.is_some() {
            return Some(map.get_mut(&pos).unwrap());
        }
        println!("Illegal input, try again");

    }
}

fn get_input_pos(player: &Player, msg: &str) -> Option<(u8, u8)> {
    loop {
        let res = read_input_pos(player, msg);
        if let Err(e) = res {
            match e {
                InputError::Back => return None,
                _ => ()
            }
        } else {
            if let Ok(pos) = res {
                return Some(pos)
            }
            println!("Malformed input, try again.");
        }
    }
}


fn read_input_pos(player: &Player, msg: &str) -> Result<(u8,u8), InputError> {
    let mut buffer = String::new();

    print!("{:?}, {msg} as x,y: ", player.color);
    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;

    if buffer.chars().next().unwrap() == 0x001B as char{
        return Err(InputError::Back)
    }


    let mut coords = vec![];
    for s in buffer.split(",") {
        let x = s.trim().parse::<u8>().map_err(InputError::Parse)?;
        coords.push(x);
    }

    if coords.len() == 2 {
        Ok((coords[0], coords[1]))
    } else {
        Err(InputError::NumArgs)
    }

}
