use std::{io::{self, Write}, collections::HashMap};
use crate::Player;

#[derive(Debug)]
pub enum InputError {
    NumArgs,
    Io(io::Error),
    Parse(std::num::ParseIntError),
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            InputError::NumArgs => write!(f, "Wrong number of arguments"),
            InputError::Io(ref err) => write!(f, "IO error: {}", err),
            InputError::Parse(ref err) => write!(f, "Parse error: {}", err),
        }
    }
}

impl std::error::Error for InputError {
    fn cause(&self) -> Option<&dyn std::error::Error> {
        match *self {
            InputError::NumArgs => None,
            InputError::Io(ref err) => Some(err),
            InputError::Parse(ref err) => Some(err),
        }
    }
}

pub fn get_valid_input<'a, T>(player: &Player, msg: &str, map: &'a mut HashMap<(u8, u8), T>) -> &'a mut T{
    let mut pos = get_position_from_user(player, msg);
    let mut res = map.get(&pos);
    while res.is_none() {
        println!("Illegal input, try again");
        pos = get_position_from_user(player, msg);
        res = map.get(&pos);
    }

    map.get_mut(&pos).unwrap()
}

fn get_position_from_user(player: &Player, msg: &str) -> (u8, u8) {
    let mut res = get_input_from_user(player, msg);
    while res.is_err() {
        println!("Malformed input, try again.");
        res = get_input_from_user(player, msg);
    }

    res.unwrap()
}


fn get_input_from_user(player: &Player, msg: &str) -> Result<(u8,u8), InputError> {
    let mut buffer = String::new();

    print!("{:?}, {msg} as x,y: ", player.color);
    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;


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
