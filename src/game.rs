
use rand::Rng;
use strum::{EnumIter, IntoEnumIterator};

use crate::face::FaceIdx;
use crate::{generation, input, placement};

use crate::board::{Board, SettlementType, Resource};
use crate::edge::EdgeIdx;
use crate::node::NodeIdx;
use crate::renderer::Renderer;
use crate::input::Action;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash)]
pub enum PlayerColor {
    Red,
    Blue,
    Orange,
    Black,
    White, 
    Green,
}

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq)]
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
                    take_preroll_action(id, self).await;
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
            self.deal_cards(roll);
            
            loop {

                let a = take_action(id, self).await;
    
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
            let idx: NodeIdx = placement::place_village_initial(&mut self.players[i], &mut self.board);
            self.render().await;
    
            placement::place_road_initial(i, self, idx);
            self.render().await;
        }
    
        for i in (0..NUM_PLAYERS).rev() {
            // do 2nd placement
            let idx: NodeIdx = placement::place_village_initial(&mut self.players[i], &mut self.board);
            self.render().await;
    
            placement::place_road_initial(i, self, idx);
            self.render().await;
    
            // give resources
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

async fn take_preroll_action(player_id: usize, game: &mut Game) -> Action {
    let (a, card) = input::get_valid_preroll_action(player_id, game);

    match a {
        Action::PlayCard => {
            if card == None {
                return a;
            }

            let card = card.unwrap();
            println!("Playing {card:?}!");
            play_card(player_id, card, game).await;
            let idx = game.players[player_id].cards.iter().position(|c| *c == card).unwrap();
            game.players[player_id].cards.remove(idx);
        }
        Action::Roll => return a,
        _ => unreachable!("Invalid action before roll!")
    }

    return a;
}

async fn take_action(player_id: usize, game: &mut Game) -> Action {
    let (a, card) = input::get_valid_action(player_id, game);

    match a {
        Action::PlaceVillage => { placement::place_village(player_id, game); },
        Action::PlaceCity    => placement::place_city(player_id, game),
        Action::PlaceRoad    => placement::place_road(player_id, game),
        Action::BuyCard      => draw_card(player_id, game),
        Action::PlayCard     => {
            if card == None {
                return a;
            }

            let card = card.unwrap();
            println!("Playing {card:?}!");
            play_card(player_id, card, game).await;
            let idx = game.players[player_id].cards.iter().position(|c| *c == card).unwrap();
            game.players[player_id].cards.remove(idx);
        }
        Action::EndTurn      => (),
        _ => unimplemented!()
    }

    return a;
}

async fn play_card(player_id: usize, card: Card, game: &mut Game) {
    match card {
        Card::Knight => { 
            let index: FaceIdx = input::play_knight(player_id, game);
            game.board.faces.get_mut(&game.board.knight_pos).expect("Bandit not on board?!").bandit = false;
            game.board.knight_pos = index;

            let face = game.board.faces.get_mut(&game.board.knight_pos).unwrap();
            face.bandit = true;

            let mut potentials: Vec<PlayerColor> = vec![];
            for n in &face.nodes {
                if let Some(s) = game.board.nodes.get(n).expect("Face claims undefined node").settlement.as_ref() {
                    potentials.push(s.player);
                }
            }

            if potentials.len() == 0 {
                return;
            }

            let col = input::steal(&potentials, player_id, game);
            let other: &mut Player = game.get_player(col);
            if other.hand.len() == 0 {
                return;
            }

            let mut nonzero = vec![];
            for i in 0..5 {
                if other.hand[i] > 0 {
                    nonzero.push(i);
                }
            }

            let res = nonzero[rand::thread_rng().gen_range(0..nonzero.len())];
            other.hand[res] -= 1;
            game.players[player_id].hand[res] += 1;

            println!("Stole 1 {:?}!", Resource::try_from(res).unwrap());
        }
        Card::RoadBuiling => {
            placement::place_road(player_id, game);
            game.render().await;
            placement::place_road(player_id, game);
            game.render().await;
        }
        Card::Monopoly => {
            let res = input::select_resource(&mut Resource::iter().collect(), 1, &game.players[player_id]);
            if res == None {
                return;
            }
            let res = res.unwrap()[0];

            for i in 0..NUM_PLAYERS {
                if i == player_id {
                    continue;
                }

                game.players[player_id].hand[res as usize] += game.players[i].hand[res as usize];
                game.players[i].hand[res as usize] = 0;
            }
            println!("{:?} took all {res:?}", game.players[player_id].color);
        }
        Card::YearOfPlenty => {
            let mut bank_resources: Vec<Resource> = vec![];
            for i in 0..5 {
                for _ in 0..game.bank.resources[i] {
                    bank_resources.push(Resource::try_from(i).unwrap());
                }
            }

            let res = input::select_resource(&mut bank_resources, 2, &game.players[player_id]);
            if res == None {
                return;
            }
            let resources = res.unwrap();

            for r in resources {
                game.bank.resources[r as usize] -= 1;
                game.players[player_id].hand[r as usize] += 1;
            }
        },
        Card::Point => unreachable!("Point card can not be played!"),
    }
}

fn draw_card(player_id: usize, game: &mut Game) {
    let card = game.bank.cards.pop().unwrap();
    game.players[player_id].cards.push(card);
    println!("Bought {card:?}!");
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

