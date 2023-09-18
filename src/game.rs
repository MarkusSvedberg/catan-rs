use std::collections::{HashSet, VecDeque};
use std::iter::zip;

use itertools::Itertools;
use rand::Rng;
use strum::EnumIter;

use crate::{generation, placement};

use crate::action::{self, Action};

use crate::board::{Board, HarborResource, Resource, SettlementType};
use crate::edge::EdgeIdx;
use crate::node::NodeIdx;
use crate::renderer::Renderer;

#[derive(Debug, Clone, Copy, EnumIter, PartialEq, Eq, Hash, Default)]
pub enum PlayerColor {
    #[default]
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
    YearOfPlenty,
}

#[derive(Debug, Default)]
pub struct Player {
    pub id: usize,

    pub color: PlayerColor,
    pub hand: [u8; 5],
    pub cards: Vec<Card>,
    pub roads: Vec<EdgeIdx>,
    pub settlements: Vec<NodeIdx>,
    pub harbors: HashSet<HarborResource>,
    pub knights: u8,
}

pub fn print_hand(hand: [u8; 5]) -> String {
    let mut s = String::from("");
    let non_zero = hand
        .iter()
        .enumerate()
        .filter(|(_, r)| **r > 0)
        .collect_vec();

    if non_zero.is_empty() {
        return String::from("nothing");
    }

    for (i, (j, res)) in non_zero.iter().enumerate() {
        s += &format!("{} {:?}", **res, Resource::try_from(*j).unwrap());
        if i != non_zero.len() - 1 {
            s += ", "
        }
    }
    s
}

impl Player {
    pub fn new(id: usize, color: PlayerColor) -> Self {
        Player {
            id,
            color,
            ..Default::default()
        }
    }
}

pub struct Game {
    pub board: Board,
    pub num_players: usize,
    pub players: Vec<Player>,
    pub scores: Vec<u8>,
    pub renderer: Renderer,
    pub bank: Bank,
    pub longest_road: Option<(PlayerColor, u8)>,
    pub largest_army: Option<(PlayerColor, u8)>,
}

pub struct Bank {
    pub resources: [u8; 5],
    pub cards: Vec<Card>,
}

impl Game {
    pub async fn new(num_players: usize) -> Self {
        let players = generation::generate_players(num_players);
        let scores = vec![0u8; num_players];

        let board = generation::generate_board();
        let mut renderer = Renderer::new(&board);

        renderer.initialize_font().await;
        renderer.render(&board).await;

        let bank = generation::generate_bank();

        Self {
            num_players,
            board,
            players,
            scores,
            renderer,
            bank,
            largest_army: None,
            longest_road: None,
        }
    }

    pub async fn turn(&mut self, turn_count: usize) -> bool {
        let scores = self
            .players
            .iter()
            .map(|p| calc_player_score(p, &self.board))
            .sorted()
            .rev()
            .collect_vec();
        let mut score_msg = String::from("Scores: ");
        for (i, (p, s)) in zip(&self.players, &scores).enumerate() {
            score_msg += &format!("{:?}: {}", p.color, *s);
            if i != scores.len() - 1 {
                score_msg += ", ";
            }
        }

        println!("------------------ TURN {turn_count} ---------------------------");
        println!("{score_msg}");
        println!("------------------------------------------------------");

        for id in 0..self.num_players {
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
            self.render().await;

            print!("Roll: {} + {} = {}", roll.0, roll.1, roll.0 + roll.1);

            if d1 + d2 != 7 {
                self.deal_cards(roll);
            } else {
                println!();
                action::knight(id, self).await;
                self.render().await;
            }

            loop {
                let a = action::take_normal_action(id, self).await;

                if check_win(id, self) {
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
        false
    }

    fn deal_cards(&mut self, roll: (u8, u8)) {
        let (d1, d2) = roll;
        let mut found = (None, None);
        for f in self.board.faces.values() {
            if f.roll != d1 + d2 {
                continue;
            }

            let res = f
                .resource_type
                .expect("Tried to push desert into player's hand?!");

            if found.0.is_none() {
                found.0 = Some(res);
            } else {
                found.1 = Some(res);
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

            // If we have found 2 faces, we know there are no more
            if found.1.is_some() {
                break;
            }
        }

        let res1 = found.0.unwrap();
        if let Some(res2) = found.1 {
            if res1 == res2 {
                println!(": dealing {res1:?}");
            } else {
                println!(": dealing {res1:?} and {res2:?}");
            }
        } else {
            println!(": dealing {res1:?}");
        }
    }

    pub fn get_player(&mut self, color: PlayerColor) -> &mut Player {
        for p in &mut self.players {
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
        for i in 0..self.num_players {
            // do placement
            let idx = placement::place_initial_village(i, self);
            self.render().await;

            placement::place_initial_road(i, self, idx);
            self.render().await;
        }

        for i in (0..self.num_players).rev() {
            // do 2nd placement
            let idx = placement::place_initial_village(i, self);
            self.render().await;

            placement::place_initial_road(i, self, idx);
            self.render().await;

            // give resources
            for face in self.board.faces.values() {
                for node in &face.nodes {
                    if *node == idx {
                        let res = face.resource_type;
                        if res.is_none() {
                            continue;
                        }
                        self.players[i].hand[res.unwrap() as usize] += 1;
                    }
                }
            }
        }
    }
}

fn check_win(player_id: usize, game: &mut Game) -> bool {
    game.scores[player_id] = calc_player_score(&game.players[player_id], &game.board);
    if let Some((color, len)) = calc_longest_road(game) {
        let id = game.get_player(color).id;
        game.scores[id] += 2;
        game.longest_road = Some((color, len));
    }

    if let Some((color, size)) = calc_largest_army(game) {
        let id = game.get_player(color).id;
        game.scores[id] += 2;
        game.largest_army = Some((color, size));
    }

    game.scores[player_id] >= 10
}

pub fn calc_player_score(p: &Player, board: &Board) -> u8 {
    let mut sum = 0;

    for pos in &p.settlements {
        let s = board
            .nodes
            .get(pos)
            .expect("tried to get settlement outside of board?!")
            .settlement
            .as_ref()
            .expect("player claims ownership of unowned settlement");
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

fn calc_largest_army(game: &Game) -> Option<(PlayerColor, u8)> {
    // note that the color red gets discarded immediately
    let target = game.longest_road.unwrap_or((PlayerColor::Red, 2)).1 + 1;

    for p in &game.players {
        if p.knights >= target {
            return Some((p.color, p.knights));
        }
    }
    None
}

fn calc_longest_road(game: &Game) -> Option<(PlayerColor, u8)> {
    let target = game.longest_road.unwrap_or((PlayerColor::Red, 4)).1 + 1;

    for p in &game.players {
        for (n1, n2) in &p.roads {
            let l1 = longest_road(p.color, n1, game);
            let l2 = longest_road(p.color, n2, game);

            if l1 >= target || l2 >= target {
                println!("{:?} got longest road!", p.color);
                return Some((p.color, u8::max(l1, l2)));
            }
        }
    }
    None
}

fn longest_road(p: PlayerColor, n: &NodeIdx, game: &Game) -> u8 {
    let mut len = 0;
    let mut visited = vec![];
    let mut queue = VecDeque::<(NodeIdx, u8)>::new();
    queue.push_back((*n, 0));
    while !queue.is_empty() {
        let (n1, depth) = queue.pop_front().unwrap();
        visited.push(n1);

        for n2 in &game.board.nodes.get(&n1).unwrap().neighbours {
            let Some(edgeidx) = game.board.get_edge(n1, *n2) else {
                continue;
            };
            let Some(col) = game.board.edges.get(&edgeidx).unwrap().road else {
                continue;
            };

            if !visited.contains(n2) && col == p {
                queue.push_back((*n2, depth + 1));
                len = depth + 1;
            }
        }
    }
    len
}
