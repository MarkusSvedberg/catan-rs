use std::hash::Hash;
use std::{
    fmt::Debug,
    io::{self, Write},
};

use itertools::Itertools;

pub fn get_from_legal<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    predicate: &impl Fn(&T) -> bool,
    msg: &str,
) -> Option<T> {
    let col: Vec<T> = iter.into_iter().collect();
    loop {
        let Some(t) = get_from(col.clone(), msg) else {
            return None;
        };

        if predicate(&t) {
            return Some(t);
        }
        println!("Illegal input, try again");
    }
}

pub fn get_from_n<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    n: usize,
    msg: &str,
) -> Option<Vec<T>> {
    let mut available: Vec<T> = iter.into_iter().collect();
    let mut output: Vec<T> = vec![];
    for _ in 0..n {
        let Some(r) = get_from(available.iter(), msg) else {
            return None
        };

        output.push(*r);
        available.remove(
            available
                .iter()
                .position(|r2| r == r2)
                .expect("Selected unavailable resource?!"),
        );
    }
    Some(output)
}

pub fn get_many_from<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    msg: &str,
) -> Option<Vec<T>> {
    let mut available: Vec<T> = iter.into_iter().collect();
    let mut output: Vec<T> = vec![];
    loop {
        if available.is_empty() {
            return Some(output);
        }

        let Some(r) = get_from(available.iter(), msg) else {
            if !output.is_empty() {
                return Some(output)
            } else {
                return None
            }
        };

        output.push(*r);
        available.remove(
            available
                .iter()
                .position(|r2| r == r2)
                .expect("Selected unavailable resource?!"),
        );
    }
}

pub fn get_many_from_replace<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    msg: &str,
) -> Option<Vec<T>> {
    let available: Vec<T> = iter.into_iter().collect();
    let mut output: Vec<T> = vec![];
    loop {
        let Some(r) = get_from(available.iter(), msg) else {
            if !output.is_empty() {
                return Some(output)
            } else {
                return None
            }
        };

        output.push(*r);
    }
}

pub fn get_from_ensure<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    msg: &str,
    failmsg: &str,
) -> T {
    let col: Vec<T> = iter.into_iter().collect();
    loop {
        let res = get_from(col.clone(), msg);

        match res {
            Some(a) => return a,
            None => println!("{failmsg}"),
        }
    }
}

pub fn get_from<T: Debug + Copy + Eq + Hash>(
    iter: impl IntoIterator<Item = T>,
    msg: &str,
) -> Option<T> {
    print! {"{msg}"};
    let col: Vec<T> = iter.into_iter().collect();
    loop {
        for (i, c) in col.iter().unique().enumerate() {
            println!("{}: {c:?}", i + 1);
        }

        let res = try_parse::<usize>("");
        match res {
            Err(InputError::Back) => return None,
            Err(_) => {
                println!("Bad input, try again.");
                continue;
            }
            Ok(_) => (),
        }

        let num = res.unwrap();
        for (i, c) in col.iter().unique().enumerate() {
            if i + 1 == num {
                return Some(*c);
            }
        }
        println!("Unrecognized option");
    }
}

pub fn parse_legal<T: Readable<T>>(predicate: &impl Fn(&T) -> bool, msg: &str, failmsg: &str) -> T {
    loop {
        let Some(t) = parse_legal_optional(predicate, msg) else {
            println!("{failmsg}");
            continue;
        };
        return t;
    }
}

pub fn parse_legal_optional<T: Readable<T>>(
    predicate: impl Fn(&T) -> bool,
    msg: &str,
) -> Option<T> {
    loop {
        let Some(t) = parse_valid::<T>(msg) else {
            return None;
        };

        if predicate(&t) {
            return Some(t);
        }
        println!("Illegal input, try again");
    }
}

fn parse_valid<T: Readable<T>>(msg: &str) -> Option<T> {
    loop {
        let res = try_parse::<T>(msg);

        match res {
            Err(InputError::Back) => return None,
            Err(_) => {
                println!("Bad input, try again.");
                continue;
            }
            Ok(t) => return Some(t),
        }
    }
}

fn try_parse<T: Readable<T>>(msg: &str) -> Result<T, InputError> {
    print! {"{msg}"};
    let mut buffer = String::new();

    io::stdout().flush().map_err(InputError::Io)?;
    io::stdin().read_line(&mut buffer).map_err(InputError::Io)?;

    if buffer.chars().next().unwrap() == 0x001B as char {
        return Err(InputError::Back);
    }

    return T::parse(buffer.trim());
}

pub trait Readable<T> {
    fn parse(buffer: &str) -> Result<T, InputError>;
}

impl Readable<usize> for usize {
    fn parse(buffer: &str) -> Result<usize, InputError> {
        buffer.trim().parse::<usize>().map_err(InputError::Parse)
    }
}

impl Readable<(u8, u8)> for (u8, u8) {
    fn parse(buffer: &str) -> Result<(u8, u8), InputError> {
        let mut coords = vec![];
        for s in buffer.split(',') {
            let x = s.trim().parse::<u8>().map_err(InputError::Parse)?;
            coords.push(x);
        }

        if coords.len() == 2 {
            Ok((coords[0], coords[1]))
        } else {
            Err(InputError::NumArgs)
        }
    }
}

#[derive(Debug)]
pub enum InputError {
    Back,
    NumArgs,
    Io(io::Error),
    Parse(std::num::ParseIntError),
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            InputError::Back => write!(f, "Player quit option"),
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
            InputError::NumArgs => None,
            InputError::Io(ref err) => Some(err),
            InputError::Parse(ref err) => Some(err),
        }
    }
}
