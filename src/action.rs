use rand::Rng;
use strum::{EnumIter, IntoEnumIterator};

use crate::face::FaceIdx;
use crate::input;
use crate::placement;
use crate::game::{Game, Bank, Card, PlayerColor, Player, NUM_PLAYERS};
use crate::board::{Resource, SettlementType};

#[derive(Debug, EnumIter, PartialEq, Eq, Clone, Copy)]
pub enum Action {
    PlaceRoad,
    PlaceVillage,
    PlaceCity,
    PlayCard,
    PlayerTrade,
    BankTrade,
    BuyCard,
    EndTurn,
    Roll,
} 

fn draw_card(player_id: usize, game: &mut Game) {
    let card = game.bank.cards.pop().unwrap();
    game.players[player_id].cards.push(card);
    println!("Bought {card:?}!");
}

pub async fn take_action(player_id: usize, game: &mut Game) -> Action {
    let (a, card) = get_valid_action(player_id, game);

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

pub async fn take_preroll_action(player_id: usize, game: &mut Game) -> Action {
    let (a, card) = get_valid_preroll_action(player_id, game);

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

pub fn get_valid_action(player_id: usize, game: &mut Game) -> (Action, Option<Card>) {
    loop {
        let player = &mut game.players[player_id];
        let mut actions: Vec<Action> = Action::iter().collect();
        actions.pop();
        // if we are out of development cards, don't offer the option of buying one
        if game.bank.cards.len() == 0 {
            actions.remove(6);
        }

        let mut msg = format!("{:?}, your hand contains: ", player.color);

        for i in 0..5 {
            if player.hand[i] > 0 {
                msg += &format!("{} {:?}, ", player.hand[i], Resource::try_from(i).unwrap());
            }
        }
        
        msg += "enter your action: \n";

        let a = input::get_from_ensure(&actions, &msg, 
                                                     "You have to choose an action...\n");

        match a {
            Action::EndTurn => return (a, None),
            Action::PlaceVillage => {
                let req = [1, 1, 1, 0, 1];
                if !check_materials(player, &req) {
                    continue;
                }

                //TODO: do not remove materials if player aborts
                remove_materials(player, &mut game.bank, &req);
                return (a, None);
            },
            Action::PlaceCity => {
                let req = [0, 0, 0, 3, 2];
                if !check_materials(player, &req) {
                    continue;
                }
                for node in &player.settlements {
                    let s = game.board.nodes.get(&node).expect("Player claimed illegal node?!").settlement.as_ref();
                    if !s.is_some_and(|st| st.settlement_type == SettlementType::Village) {
                        continue;
                        
                    }
                    // actually removes materials before we choose the location
                    remove_materials(player, &mut game.bank, &req);
                    return (a, None);
                }
                println!("Illegal action, no villages to upgrade!\n");
            }
            Action::PlaceRoad => {
                let req = [1, 1, 0, 0, 0];
                if !check_materials(&player, &req) {
                    continue;
                }
                remove_materials(player, &mut game.bank, &req);
                return (a, None);
            }
            Action::BuyCard => {
                if game.bank.cards.len() == 0 {
                    println!("Can't buy development cards, none available");
                    continue;
                }

                let req = [0, 0, 1, 1, 1];
                if !check_materials(&player, &req) {
                    continue;
                }
                

                remove_materials(player, &mut game.bank, &req);
                return (a, None);
            }

            Action::PlayCard => {
                let playable = player.cards.iter().cloned().filter(|c| *c != Card::Point).collect::<Vec<Card>>();
                if playable.len() == 0 {
                    println!("No playable cards...");
                    continue;
                }

                let card = input::get_from(&playable, "Select a card to play:");
                return (a, card)
            }
            Action::BankTrade => todo!(),
            Action::PlayerTrade => todo!(),

            _ => unreachable!("Unknown action?!")
         }
    }
}

pub fn get_valid_preroll_action(player_id: usize, game: &mut Game) -> (Action, Option<Card>){
    loop {
        let player = &mut game.players[player_id];
        let mut msg = format!("{:?}, your hand contains: ", player.color);

        for i in 0..5 {
            if player.hand[i] > 0 {
                msg += &format!("{} {:?}", player.hand[i], Resource::try_from(i).unwrap());
                if i != 4 {
                    msg += ", ";
                } else {
                    msg += ". ";
                }
            }
        }
        msg += ". You have a development card. Do you want to act before rolling?";

        let a = input::get_from_ensure(&vec![Action::PlayCard, Action::Roll], 
                                                     &msg, "You have to choose an action...\n");
        match a {
            Action::PlayCard => {
                let playable = player.cards.iter().cloned().filter(|c| *c != Card::Point).collect::<Vec<Card>>();
                if playable.len() == 0 {
                    println!("No playable cards...");
                    continue;
                }

                let card = input::get_from(&playable, "Select a card to play:");
                return (a, card)
            }
            Action::Roll => return (a, None),
            _ => unimplemented!("Invalid preroll action")
         }
    }
}

async fn play_card(player_id: usize, card: Card, game: &mut Game) {
    match card {
        Card::Knight => { 
            let index: FaceIdx = input::parse_legal(&|i: &FaceIdx| game.board.faces.contains_key(i), 
                                                               "Choose where to place the knight as x,y: ", 
                                                               "You have to place the knight...\n");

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

            let col = input::get_from_ensure(&potentials, 
                                                           "Choose who to steal from!\n", 
                                                       "You have to choose someone...");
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
            let Some(res) = input::get_from(&Resource::iter().collect(),
                                                              "Select your resource: \n") else {
                return;
            };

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

            let Some(resources) = input::get_from_n(&bank_resources, 2,
                                                                         "Select your resource: \n") else {
                return;
            };

            for r in resources {
                game.bank.resources[r as usize] -= 1;
                game.players[player_id].hand[r as usize] += 1;
            }
        },
        Card::Point => unreachable!("Point card can not be played!"),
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

fn remove_materials(player: &mut Player, bank: &mut Bank, requirement: &[u8; 5]) {
    for i in 0..5 {
        player.hand[i] -= requirement[i];
        bank.resources[i] += requirement[i];
    }
}