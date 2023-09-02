
use rand::Rng;
use strum::EnumIter;

use crate::{generation, input, placement};

use crate::board::{Board, Resource, SettlementType};
use crate::edge::EdgeIdx;
use crate::node::NodeIdx;
use crate::renderer::Renderer;
use crate::input::Action;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq)]
pub enum PlayerColor {
    Red,
    Blue,
    Orange,
    Black,
    White, 
    Green,
}

#[derive(Debug)]
pub struct Player {
    pub id: usize,

    pub color: PlayerColor,
    pub hand: Vec<Resource>,
    pub roads: Vec<EdgeIdx>,
    pub settlements: Vec<NodeIdx>,
}

const NUM_PLAYERS: usize = 4;

pub struct Game {
    pub board: Board,
    pub players: Vec<Player>,
    pub scores: [u8; NUM_PLAYERS],
    pub renderer: Renderer,
}

impl Game {
    pub async fn new() -> Self {
        let players = generation::generate_players(NUM_PLAYERS);
        let scores = [0u8; NUM_PLAYERS];
        
        let mut board = generation::generate_board();
        let mut renderer = Renderer::new(&mut board);

        renderer.initialize_font().await;
        renderer.render(&board).await;

        Self { board, players, scores, renderer }
    }

    pub async fn turn(&mut self) -> bool{
        for id in 0..NUM_PLAYERS {
            loop {
                // TODO: pre-roll action
                let d1 = rand::thread_rng().gen_range(1u8..7);
                let d2 = rand::thread_rng().gen_range(1u8..7);
                let roll = (d1, d2);

                self.board.roll = roll;
                self.render().await;            

                self.deal_cards(roll);

                let a = take_action(&mut self.players[id], &mut self.board);
    
                if check_win(&mut self.players[id], &mut self.scores, &self.board) {
                    println!("{:?} won!", self.players[id].color);
                    return true;
                }
                
                self.render().await;
    
                if a  == Action::EndTurn {
                    break;
                }
            }                
            println!()
        }
        return false;
    }

    fn deal_cards(&mut self, roll: (u8, u8)) {
        let (d1, d2) = roll;
        let mut found = 0;
        if d1 + d2 == 7 {
            return;
        }

        for (_, f) in &self.board.faces {
            if f.roll == d1 + d2 {
                found += 1;

                for n in &f.nodes {
                    let s = self.board.nodes.get(n).expect("face owns node not on board?!").settlement.as_ref();
                    if s.is_none() {
                        continue;
                    }

                    for p in &mut self.players {
                        if p.color == s.unwrap().player {
                            p.hand.push(f.resource_type.expect("Tried to push desert into player's hand?!"));

                            if s.unwrap().settlement_type == SettlementType::City {
                                p.hand.push(f.resource_type.expect("Tried to push desert into player's hand?!"));
                            }
                        }
                    }
                }
                // If we have found 2 faces 
                if found >= 2 {
                    return;
                }
            }
        }
    }

    pub async fn render(&self) {
        self.renderer.render(&self.board).await;
    }
}

fn check_win(p: &mut Player, scores: &mut [u8; NUM_PLAYERS], board: &Board) -> bool {
    scores[p.id] = calc_player_score(p, &board);
    if scores[p.id] >= 10 { true } else { false }
}

fn take_action(p: &mut Player, board: &mut Board) -> Action {
    let a = input::get_valid_action(p, board);

    match a {
        Action::PlaceVillage => placement::place_village(p, board),
        Action::PlaceCity    => placement::place_city(p, board),
        Action::EndTurn      => (),
        _ => unimplemented!()
    }

    return a;
}

fn calc_player_score(p: &Player, board: &Board) -> u8 {
    let mut sum = 0;

    for pos in &p.settlements {
        let s = board.nodes.get(pos).expect("tried to get settlement outside of board?!")
                                                 .settlement.as_ref().expect("player claims ownership of unowned settlement");
        match s.settlement_type {
            SettlementType::Village => sum += 1,
            SettlementType::City => sum += 2,
        }
    }
    sum
}