use std::iter::zip;

use itertools::fold;
use rand::Rng;
use strum::{EnumIter, IntoEnumIterator};

use crate::board::HarborResource;
use crate::board::Resource;
use crate::face::FaceIdx;
use crate::game::{Bank, Card, Game, Player, PlayerColor};
use crate::input;
use crate::placement;

#[derive(Debug, EnumIter, PartialEq, Eq, Clone, Copy, Hash)]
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

pub async fn take_preroll_action(player_id: usize, game: &mut Game) -> Action {
    let player = &game.players[player_id];

    let mut msg = format!("\n{:?}, your hand contains: ", player.color);

    let non_zero: Vec<(usize, &u8)> = player
        .hand
        .iter()
        .enumerate()
        .filter(|(_, res)| **res > 0)
        .collect();

    for (i, res) in &non_zero {
        msg += &format!("{} {:?}", res, Resource::try_from(*i).unwrap());
        if *i != non_zero.len() - 1 {
            msg += ", ";
        }
    }
    msg += ". You have a development card. Do you want to act before rolling?\n";

    take_action([Action::PlayCard, Action::Roll], player_id, game, &msg).await
}

pub async fn take_normal_action(player_id: usize, game: &mut Game) -> Action {
    let mut actions: Vec<Action> = Action::iter().collect();
    actions.pop(); // The roll action is not available for a standard action
                   // if we are out of development cards, don't offer the option of buying one

    let player = &game.players[player_id];
    let mut msg = format!("\n{:?}, your hand contains: ", player.color);
    for i in 0..5 {
        if player.hand[i] > 0 {
            msg += &format!("{} {:?}, ", player.hand[i], Resource::try_from(i).unwrap());
        }
    }
    msg += "enter your action:\n";

    // filter actions that we can't do
    let possible_actions = actions
        .iter()
        .filter(|a| can_do_action(player_id, game, **a))
        .cloned()
        .collect::<Vec<Action>>();

    take_action(possible_actions, player_id, game, &msg).await
}

pub async fn take_action(
    actions: impl IntoIterator<Item = Action>,
    player_id: usize,
    game: &mut Game,
    msg: &str,
) -> Action {
    let mut a = None;

    let actions = actions.into_iter().collect::<Vec<Action>>();
    while a.is_none() {
        a = input::get_from(actions.clone(), msg);
    }
    let a = a.unwrap();

    use Action as A;
    let did = match a {
        A::PlaceRoad | A::PlaceVillage | A::PlaceCity => placement::place(player_id, game, a),
        A::BuyCard => {
            draw_card(player_id, game);
            true
        }
        A::PlayCard => play_card(player_id, game).await,
        A::EndTurn | A::Roll => true,

        A::BankTrade => bank_trade(player_id, game),
        A::PlayerTrade => player_trade(player_id, None, game),
    };

    if a == A::PlayCard && did {
        game.players[player_id].knights += 1;
    }

    if did {
        remove_materials(&mut game.players[player_id], &mut game.bank, a);
    }

    a
}

fn can_do_action(player_id: usize, game: &Game, a: Action) -> bool {
    let player = &game.players[player_id];
    match a {
        Action::PlaceVillage => {
            let req = [1, 1, 1, 0, 1];
            placement::can_place_village(player, &game.board) && check_materials(player, &req)
        }
        Action::PlaceCity => {
            let req = [0, 0, 0, 3, 2];
            placement::can_place_city(player, &game.board) && check_materials(player, &req)
        }
        Action::PlaceRoad => {
            let req = [1, 1, 0, 0, 0];
            placement::can_place_road(player, &game.board) && check_materials(player, &req)
        }

        Action::BuyCard => {
            let req = [0, 0, 1, 1, 1];
            !game.bank.cards.is_empty() && check_materials(player, &req)
        }
        Action::PlayCard => {
            player
                .cards
                .iter()
                .cloned()
                .filter(|c| *c != Card::Point)
                .count()
                > 0
        }

        Action::BankTrade => {
            let prices = get_trade_prices(player);
            let mut reqs = [[0; 5]; 5];

            #[allow(clippy::manual_memcpy)]
            for i in 0..5 {
                reqs[i][i] = prices[i];
            }

            fold(reqs, false, |acc, req| check_materials(player, &req) || acc)
        }
        Action::PlayerTrade => {
            // if we have cards and someone else has cards
            player.hand.iter().sum::<u8>() > 0
                && game
                    .players
                    .iter()
                    .any(|p| p.color != player.color && p.hand.iter().sum::<u8>() > 0)
        }
        Action::EndTurn | Action::Roll => true,
    }
}

fn get_trade_prices(player: &Player) -> [u8; 5] {
    let default = if player.harbors.contains(&HarborResource::Wildcard) {
        3
    } else {
        4
    };
    let mut prices = [default; 5];

    for res in &player.harbors {
        if let HarborResource::Resource(res) = res {
            prices[*res as usize] = 2;
        }
    }

    prices
}

fn bank_trade(player_id: usize, game: &mut Game) -> bool {
    let player = &mut game.players[player_id];

    let mut tradable = vec![];
    let prices = get_trade_prices(player);

    for (i, (hand, price)) in zip(player.hand, prices).enumerate() {
        if hand >= price {
            tradable.push(Resource::try_from(i).unwrap());
        }
    }

    let mut msg = String::from("Which resource do you want to trade in?");
    if !player.harbors.is_empty() {
        msg += " You have a:";
    }

    for (i, h) in player.harbors.iter().enumerate() {
        if let HarborResource::Resource(res) = h {
            msg += &format!(" 2:1 {:?} port", *res);
        } else {
            msg += " 3:1 port";
        }
        if i != player.harbors.len() {
            msg += ", "
        }
    }
    msg += "\n";

    let Some(trade_in) = input::get_from(tradable, &msg) else {
        return false;
    };

    let Some(recieve) = input::get_from_legal(Resource::iter().filter(|r| *r != trade_in),
                                                        &|res: &Resource| game.bank.resources[*res as usize] > 0
                                                                                     && *res != trade_in,
                                                        "Which resource do you want to recieve?\n") else {
        return false;
    };
    game.bank.resources[recieve as usize] -= 1;
    game.bank.resources[trade_in as usize] += prices[trade_in as usize];

    player.hand[recieve as usize] += 1;
    player.hand[trade_in as usize] -= prices[trade_in as usize];
    true
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum TradeResponse {
    Yes(usize),
    No(usize),
    Counter(usize),
}

impl std::fmt::Debug for TradeResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Yes(_) => write!(f, "Yes")?,
            Self::No(_) => write!(f, "No")?,
            Self::Counter(_) => write!(f, "Counter")?,
        }
        Ok(())
    }
}

struct TradeResponseIterator {
    variants: Vec<TradeResponse>,
}

impl TradeResponseIterator {
    fn new(id: usize) -> Self {
        TradeResponseIterator {
            variants: vec![
                TradeResponse::Counter(id),
                TradeResponse::No(id),
                TradeResponse::Yes(id),
            ],
        }
    }
}

impl Iterator for TradeResponseIterator {
    type Item = TradeResponse;

    fn next(&mut self) -> Option<Self::Item> {
        self.variants.pop()
    }
}

fn player_trade(player_id: usize, other_id: Option<usize>, game: &mut Game) -> bool {
    let my_color = game.players[player_id].color;

    println!("{:?}, what do you offer?", my_color);
    let mut my_cards = vec![];
    for i in 0..5 {
        let num = game.players[player_id].hand[i];
        for _ in 0..num {
            my_cards.push(Resource::try_from(i).unwrap());
        }
    }

    let Some(offer) = input::get_many_from(my_cards.iter().cloned(), "Select a card to offer (Esc to finish)\n") else {
        return false;
    };
    println!("{:?}, What do you want to recieve?", my_color);
    let Some(recieve) = input::get_many_from_replace(Resource::iter(), "Select a card to recieve (Esc to finish)\n") else {
        return false;
    };
    let mut ret = [0u8; 5];
    for res in &offer {
        ret[*res as usize] += 1;
    }

    let mut req = [0u8; 5];
    for res in &recieve {
        req[*res as usize] += 1;
    }

    let response = {
        if let Some(id) = other_id {
            suggest_trade(player_id, id, ret, req, game)
        } else {
            let mut res = TradeResponse::No(0);
            for p in &game.players {
                //TODO: leaks info
                if p.color == game.players[player_id].color || !check_materials(p, &req) {
                    continue;
                }

                res = suggest_trade(player_id, p.id, ret, req, game);
                match res {
                    TradeResponse::No(_) => (),
                    _ => break,
                }
            }
            res
        }
    };

    let id = match response {
        TradeResponse::Yes(id) => id,
        TradeResponse::No(_) => {
            println!("No one accepted the trade.");
            return false;
        }
        TradeResponse::Counter(id) => return player_trade(id, Some(player_id), game),
    };

    for res in offer {
        game.players[player_id].hand[res as usize] -= 1;
        game.players[id].hand[res as usize] += 1;
    }

    for res in recieve {
        game.players[player_id].hand[res as usize] += 1;
        game.players[id].hand[res as usize] -= 1;
    }

    true
}

fn suggest_trade(
    player_id: usize,
    other_id: usize,
    ret: [u8; 5],
    req: [u8; 5],
    game: &Game,
) -> TradeResponse {
    let mut msg = format!("{:?}, do you accept: Your ", game.players[other_id].color);
    for (i, res) in req.iter().enumerate() {
        if *res == 0 {
            continue;
        }

        msg += &format!("{} {:?}", *res, Resource::try_from(i).unwrap());
        if i != req.iter().count() {
            msg += ", ";
        }
    }
    msg += &format!("for {:?}'s ", game.players[player_id].color);
    for (i, res) in ret.iter().enumerate() {
        if *res == 0 {
            continue;
        }

        msg += &format!("{} {:?}", *res, Resource::try_from(i).unwrap());
        if i != ret.iter().count() {
            msg += ", ";
        }
    }
    msg += "?\n";

    input::get_from(TradeResponseIterator::new(other_id), &msg)
        .unwrap_or(TradeResponse::No(other_id))
}

async fn play_card(player_id: usize, game: &mut Game) -> bool {
    let playable = game.players[player_id]
        .cards
        .iter()
        .cloned()
        .filter(|c| *c != Card::Point)
        .collect::<Vec<Card>>();

    let Some(card) = input::get_from(playable, "Select a card to play:\n") else { 
        return false;
    };

    println!("Playing {card:?}!");

    match card {
        Card::Knight => knight(player_id, game).await,
        Card::RoadBuiling => road_building(player_id, game).await,
        Card::Monopoly => monopoly(player_id, game),
        Card::YearOfPlenty => year_of_plenty(player_id, game),
        Card::Point => unreachable!("Point card can not be played!"),
    }

    let idx = game.players[player_id]
        .cards
        .iter()
        .position(|c| *c == card)
        .unwrap();
    game.players[player_id].cards.remove(idx);
    true
}

fn draw_card(player_id: usize, game: &mut Game) {
    let card = game.bank.cards.pop().unwrap();
    game.players[player_id].cards.push(card);
    println!("Bought {card:?}!");
}

pub async fn knight(player_id: usize, game: &mut Game) {
    let msg = format!(
        "{:?}, choose where to place the knight as x,y: ",
        game.players[player_id].color
    );

    let index: FaceIdx = input::parse_legal(
        &|i: &FaceIdx| game.board.faces.contains_key(i) && *i != game.board.knight_pos,
        &msg,
        "You have to place the knight...\n",
    );

    // move bandit to new face
    game.board
        .faces
        .get_mut(&game.board.knight_pos)
        .expect("Bandit not on board?!")
        .bandit = false;
    game.board.knight_pos = index;
    let face = game.board.faces.get_mut(&game.board.knight_pos).unwrap();
    face.bandit = true;

    // Find out which opponents are adjacent to the robber
    let mut opponents: Vec<PlayerColor> = vec![];
    for n in &face.nodes {
        if let Some(s) = game.board.nodes.get(n).unwrap().settlement.as_ref() {
            if s.player != game.players[player_id].color && !opponents.contains(&s.player) {
                opponents.push(s.player);
            }
        }
    }
    if opponents.is_empty() {
        return;
    }
    game.render().await;

    let col = {
        if opponents.len() > 1 {
            // Select who to rob
            input::get_from_ensure(
                opponents,
                "Choose who to steal from!\n",
                "You have to steal from someone...",
            )
        } else {
            opponents[0]
        }
    };

    let other: &mut Player = game.get_player(col);
    if other.hand.iter().sum::<u8>() == 0 {
        return;
    }

    // Determine which card to steal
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

async fn road_building(player_id: usize, game: &mut Game) {
    let mut num = 0;
    while num < 2 {
        if placement::place(player_id, game, Action::PlaceRoad) {
            num += 1;
        } else {
            println!("you have to place your road...\n");
        }
        game.render().await;
    }
}

fn monopoly(player_id: usize, game: &mut Game) {
    let Some(res) = input::get_from(Resource::iter(),
                                         "Select your resource: \n") else { return };

    for i in 0..game.num_players {
        if i == player_id {
            continue;
        }

        game.players[player_id].hand[res as usize] += game.players[i].hand[res as usize];
        game.players[i].hand[res as usize] = 0;
    }
    println!("{:?} took all {res:?}", game.players[player_id].color);
}

fn year_of_plenty(player_id: usize, game: &mut Game) {
    let mut bank_resources: Vec<Resource> = vec![];
    for i in 0..5 {
        for _ in 0..game.bank.resources[i] {
            bank_resources.push(Resource::try_from(i).unwrap());
        }
    }

    let Some(resources) = input::get_from_n(bank_resources, 2,
                                                      "Select your resource: \n") else {
        return;
    };

    for r in resources {
        game.bank.resources[r as usize] -= 1;
        game.players[player_id].hand[r as usize] += 1;
    }
}

fn check_materials(player: &Player, requirement: &[u8; 5]) -> bool {
    let mut enough = true;
    for (res, req) in zip(player.hand, requirement) {
        let has = res >= *req;
        enough &= has;
    }
    enough
}

fn remove_materials(player: &mut Player, bank: &mut Bank, a: Action) {
    let requirement = match a {
        Action::PlaceRoad => [1, 1, 0, 0, 0],
        Action::PlaceVillage => [1, 1, 1, 0, 1],
        Action::PlaceCity => [0, 0, 0, 3, 2],
        Action::BuyCard => [0, 0, 1, 1, 1],
        // TODO: these remove their own materials. Try to harmonize?
        Action::PlayerTrade => [0, 0, 0, 0, 0],
        Action::BankTrade => [0, 0, 0, 0, 0],
        _ => [0, 0, 0, 0, 0],
    };

    for ((res_p, res_b), req) in player
        .hand
        .iter_mut()
        .zip(bank.resources.iter_mut())
        .zip(requirement)
    {
        *res_p -= req;
        *res_b += req;
    }
}
