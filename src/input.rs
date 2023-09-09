use std::{io::{self, Write}, collections::HashMap};
use itertools::Itertools;

use crate::action::Action;
use crate::board::Resource;
use crate::game::{Card, Game, PlayerColor};
use crate::face::FaceIdx;
use crate::game::Player;

pub fn read_card(player: &Player) -> Option<Card> {
    loop {
        let res = read_input_card(player);
        match res {
            Err(InputError::Back) => return None,
            _ => (),
        }

        if let Ok(c) = res {
            return Some(c);
        }
        println!("Unrecognized option, try again.");
    }
}

fn read_input_card(player: &Player) -> Result<Card, InputError> {
    let mut buffer = String::new();

    print!("\n{:?}, enter which card to play:\n", player.color);
    
    for (i,c) in player.cards.iter().enumerate() {
        if *c == Card::Point {
            continue;
        }
        println!("{}: {c:?}", i+1);
    }

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;

    if buffer.chars().next().unwrap() == 0x001B as char{
        return Err(InputError::Back)
    }

    let num = buffer.trim().parse::<u8>().map_err(InputError::Parse)?;

    for (i,c) in player.cards.iter().enumerate() {
        if *c == Card::Point {
            continue;
        }

        if i+1 == num as usize {
            return Ok(*c);
        }
    }

    Err(InputError::BadNum)

}

pub fn get_action(player: &Player, actions: &Vec<Action>, msg: &str) -> Action {
    loop {
        let res = read_input_action(player, actions, msg);
        if let Ok(a) = res {
            return a;
        }
        println!("Unrecognized option, try again.");
    }
}

fn read_input_action(player: &Player, actions: &Vec<Action>, msg: &str) -> Result<Action, InputError> {
    let mut buffer = String::new();

    print!("\n{:?}, {msg} Hand: ", player.color);
    for i in 0..5 {
        if player.hand[i] > 0 {
            print!("{} {:?}", player.hand[i], Resource::try_from(i).unwrap());
            if i != 4 {
                print!(", ");
            } else {
                print!(". ")
            }
        }
    }
    println!();
    
    for (i,a) in actions.iter().enumerate() {
        println!("{}: {a:?}", i+1);
    }

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;


    let num = buffer.trim().parse::<u8>().map_err(InputError::Parse)?;

    for (i,a) in actions.iter().enumerate() {
        if i+1 == num as usize {
            return Ok(*a);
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

pub fn select_knight_location(player_id: usize, game: &mut Game) -> FaceIdx {
    loop {
        let res = get_valid_input_pos(&game.players[player_id],
                                                         "enter the face to place knight on", 
                                                         &mut game.board.faces);

        match res {
            Some(face) => return face.index,
            None => println!("You have to place the knight...")
        }
    }
}

pub fn select_steal_player(potentials: &Vec<PlayerColor>, player_id: usize, game: &mut Game) -> PlayerColor {
    loop {
        let res = try_select_player(potentials, player_id, game);

        match res {
            Ok(col) => return col,
            Err(InputError::Back) => println!("You have to steal from someone..."),
            _ => println!("Unrecognized option, try again."),
        }
    }
}

fn try_select_player(potentials: &Vec<PlayerColor>, player_id: usize, game: &mut Game) -> Result<PlayerColor, InputError> {
    let mut buffer = String::new();

    print!("\n{:?}, enter player to steal from:\n", game.players[player_id].color);
    
    for (i, p) in potentials.iter().enumerate() {
        println!("{}: {p:?}", i+1);
    }

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;

    if buffer.chars().next().unwrap() == 0x001B as char{
        return Err(InputError::Back)
    }

    let num = buffer.trim().parse::<u8>().map_err(InputError::Parse)?;

    for (i, p) in potentials.iter().enumerate() {
        if i+1 == num as usize {
            return Ok(*p);
        }
    }

    Err(InputError::BadNum)
}

pub fn select_resource(v: &mut Vec<Resource>, num: u8, player: &Player) -> Option<Vec<Resource>> {
    let mut resources: Vec<Resource> = vec![];
    for _ in 0..num {
        loop {
            let result = try_select_resource(&v, player);
            match result {
                Err(InputError::Back) => return None,
                _ => (),
            }
    
            if let Ok(r) = result {
                resources.push(r);
                v.remove(v.iter().position(|r2| r == *r2).unwrap());
                break;
            }
            println!("Unrecognized option, try again.");
        }
    }
    Some(resources)
}

fn try_select_resource(v: &Vec<Resource>, player: &Player) -> Result<Resource, InputError>{
    let mut buffer = String::new();

    print!("\n{:?}, enter which resource to get:\n", player.color);
    
    for (i, a) in v.iter().unique().enumerate() {
        println!("{}: {a:?}", i+1);
    }

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;

    if buffer.chars().next().unwrap() == 0x001B as char{
        return Err(InputError::Back)
    }

    let num = buffer.trim().parse::<u8>().map_err(InputError::Parse)?;

    for (i,r) in v.iter().unique().enumerate() {
        if i+1 == num as usize {
            return Ok(*r);
        }
    }

    Err(InputError::BadNum)
}
