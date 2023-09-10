use rand::Rng;
use strum::EnumIter;

use crate::{generation, placement};

use crate::action::{self, Action};

use crate::board::{Board, SettlementType};
use crate::edge::EdgeIdx;
use crate::node::NodeIdx;
use crate::renderer::Renderer;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    Red,
    Blue,
    Orange,
    Black,
    White, 
    Green,
}

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash)]
pub enum Card {
    RoadBuiling,
    Monopoly,
    Knight,
    Point,
    YearOfPlenty
}

#[derive(Debug)]
pub struct Player {
    pub id: usize,

    pub color: PlayerColor,
    pub hand: [u8; 5],
    pub cards: Vec<Card>,
    pub roads: Vec<EdgeIdx>,
    pub settlements: Vec<NodeIdx>,
}

pub const NUM_PLAYERS: usize = 2;

pub struct Game {
    pub board: Board,
    pub players: Vec<Player>,
    pub scores: [u8; NUM_PLAYERS],
    pub renderer: Renderer,
    pub bank: Bank,
}

pub struct Bank {
    pub resources: [u8; 5],
    pub cards: Vec<Card>,
}

impl Game {
    pub async fn new() -> Self {
        let players = generation::generate_players(NUM_PLAYERS);
        let scores = [0u8; NUM_PLAYERS];
        
        let mut board = generation::generate_board();
        let mut renderer = Renderer::new(&mut board);

        renderer.initialize_font().await;
        renderer.render(&board).await;

        let bank = generation::generate_bank();

        Self { board, players, scores, renderer, bank }
    }

    pub async fn turn(&mut self) -> bool{
        for id in 0..NUM_PLAYERS {
            for c in &self.players[id].cards {
                if *c != Card::Point {
                    action::take_preroll_action(id, self).await;
                    break;
                }
            }
            self.render().await; 

            let d1 = rand::thread_rng().gen_range(1u8..7);
            let d2 = rand::thread_rng().gen_range(1u8..7);
            let roll = (d1, d2);

            self.board.roll = roll;
            println!("Roll: {d1} + {d2} = {}", d1+d2);
            self.render().await;

            if d1 + d2 != 7 {
                self.deal_cards(roll);                
            } else {
                action::knight(id, self).await;
                self.render().await;
            }
            
            loop {
                let a = action::take_normal_action(id, self).await;
    
                if check_win(&mut self.players[id], &mut self.scores, &self.board) {
                    println!("{:?} won!", self.players[id].color);
                    return true;
                }
                
                self.render().await;
    
                if a == Action::EndTurn {
                    break;
                }
            }                
            println!()
        }
        return false;
    }

    fn deal_cards(&mut self, roll: (u8, u8)) {
        let (d1, d2) = roll;
        if d1 + d2 == 7 {
            return;
        }

        let mut found = 0;
        for (_, f) in &self.board.faces {
            if f.roll != d1 + d2 {
                continue;
            }

            for n in &f.nodes {
                let Some(s) = self.board.nodes.get(n).expect("face owns node not on board?!").settlement.as_ref() else {
                    continue;
                };

                let Some(p) = self.players.iter_mut().find(|p| p.color == s.player) else {
                    continue;
                };

                let num = match s.settlement_type {
                    SettlementType::Village => 1,
                    SettlementType::City => 2,
                };

                let res = f.resource_type.expect("Tried to push desert into player's hand?!");

                // We found a resource to push to player p. Ensure that the resource is available in the bank.
                if self.bank.resources[res as usize] < num {
                    p.hand[res as usize] += self.bank.resources[res as usize];
                    self.bank.resources[res as usize] = 0;
                    println!("Bank ran out of {res:?}!");
                } else {
                    p.hand[res as usize] += num;
                    self.bank.resources[res as usize] -= num;
                }

            }

            found += 1;
            // If we have found 2 faces, we know there are no more
            if found >= 2 {
                return;
            }
        }
    }

    pub fn get_player(&mut self, color: PlayerColor) -> &mut Player {
        for p in &mut self.players{
            if p.color == color {
                return p;
            }
        }
        unreachable!("Searched for player not in game!")
    }

    pub async fn render(&self) {
        self.renderer.render(&self.board).await;
    }

    pub async fn setup(&mut self) {
        for i in 0..NUM_PLAYERS {
            // do placement
            let idx = placement::place_initial(i, self, Action::PlaceVillage, None);
            self.render().await;
    
            placement::place_initial(i, self, Action::PlaceRoad, idx);
            self.render().await;
        }
    
        for i in (0..NUM_PLAYERS).rev() {
            // do 2nd placement
            let idx = placement::place_initial(i, self, Action::PlaceVillage, None);
            self.render().await;
    
            placement::place_initial(i, self, Action::PlaceRoad, idx);
            self.render().await;
    
            // give resources
            let idx = idx.unwrap();
            for (_, face) in &self.board.faces {
                for node in &face.nodes {
                    if *node == idx {
                        let res = face.resource_type;
                        if res == None {
                            continue;
                        }
                        self.players[i].hand[res.unwrap() as usize] += 1;
                    }
                }
            }
        }
    }
}

fn check_win(p: &mut Player, scores: &mut [u8; NUM_PLAYERS], board: &Board) -> bool {
    scores[p.id] = calc_player_score(p, &board);
    if scores[p.id] >= 10 { true } else { false }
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
    for card in &p.cards {
        if *card == Card::Point {
            sum += 1;
        }
    }

    sum
}

