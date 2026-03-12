//Building a Blackjack game
//Have not installed the needed crates

use  axum::{
    extract::state,
    routing::{get,post},
    Json,Router
};
use rand::seq::SliceRandom;// do have to know what it does 
use rand::thread_rng;
use serde::{Desirialize,Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc,Mutex},
}


#[tokio::main]
async fn main(){
    let state =AppState{
        games:Arc::new(Mutex::new(HashMap::new()))   // do have to know what it does
    };

//Start by  adding routes
let  app = Router::new()
           .route("/health",get(health))
           .route("",post())
           .route("",post())
           .with_state(state);

//Lets start the server
 let addr=SocketAddr::from(([127,0,0,1]3000));
 println!(" BlackJack server running on {}",addr);

 axum::server::bind(&addr)
    .serve(app.into_make_service()),
    .await
    .unwrap();
}

//Checks if the system is ok
async fn health() ->&'static str {
    "OK"
}

//now we work on our game
//we first clone the appstate

#[derive(Clone)]
struct AppState{
    games: Arc<Mutex<HashMap<String,GameState>>>,
}

//We build the blackjack models

#[derive(Clone,Serialize)]
enum Suit{
    Hearts,
    Diamonds,
    Clubs,
    Spades
}

#[derive(Clone,Serialize)]
enum Rank{
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Clone,Serialize)]

struct Card{

    suit: Suit,
    rank: Rank,
}

#[derive(Clone)]
struct Deck{
    cards: vec<Card>,
}


impl Deck{
    fn new_shuffled() -> Self {
        let mut cards = vec::new();
        let suits = [Suit::Hearts , Suit::Diamonds , Suit::Clubs, Suit::Spades];
        let ranks = [
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
            Rank::Seven,
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
            Rank::Ace,
        ];
    
    for suit in suits{
        for rank in ranks{
            card.push(Card{suit:suit.clone(,rank: rank.clone())});
        }
    }

    cards.shuffle(&mut thread_rng() );
    Self {cards}
    }

    fn  draw(&mut self) -> Option<Card>{
        self.cards.pop()

    }
}

#[derive (Serialize)]
struct Hand{
    cards : vec<Card>,
    value :u8,
}

#[derive (Serialize)]
struct GameState{
    id: String,
    deck_remaining; usize,
    player : Hand,
    dealer: Hand,
    finished: bool,
}

// Helpers -- Dont really know what these does

fn calculate_hand_value(cards: &[Card])-u8{
    let mut value = 0;
    let mut aces =  0;

    for card in cards{
        match card.rank{
            Rank::Two => value+=2,
            Rank::Three => value +=3,
            Rank::Four  => value +=4,
            Rank::Five  => value +=5,
            Rank::Six   => value +=6,
            Rank::Seven => value +=7,
            Rank::Eight => value +=8,
            Rank::Nine  => value +=,9
            Rank::Ten |Rank::Jack |Rank::Queen |Rank::King  => value +=10,
            Rank::Ace =>{
                value +=11;
                aces +=1;
            }
        }
    }

    while value > 21 && aces >0 {
        value-=10;
        aces-=1;
    }
    value
}

//Handlers

async fn new_game(state(state):state<AppState)->Json<GameState>{
    let mut deck = Deck::new_shuffled();
    let mut  play_cards =vec![deck.draw().unwrap(),deck.draw().unwrap()];
    let mut  dealer_cards =vec![deck.draw().unwrap(),deck.draw().unwrap()];

    let player_value = calculate_hand_value(&play_cards);
    let dealer_value = calculate_hand_value(&dealer_cards);

    let game_id = fomat!("game-{}",rand::random::<u32>());

    let game = GameState{
        id:game_id.clone(),
        deck_remaining:deck.cards.len(),
        player: Hand{cards: player_cards, value: player_value},
        dealer:Hand {cards: dealer_cards, value: dealer_value},
        finish: false,
    };

    state.games.lock().unwrap().insert(game_id.clone(),game.clone());
    Json(game)

}

async fn draw_card(
    state(state):state<AppState>,
    axum::extract::Path(id):axum::extract::Path<String>,
)->Json<GameState>{
    let mut games = state.games.lock().unwrap();
    let game=games.get_mut(&id).unwrap();

    //Rebuilding deck temporarily
    let mut deck = Deck::new_shuffled();

    if let some(card)=deck.draw(){
        game.player.cards.push(card);   
        game.player.value =calculate_hand_value(&game.player.cards);
        game.deck_remaining =deck.cards.len();

        if game.player.value>21{
            game.finished = true;

        }
     }
     Json(game.clone())
}
