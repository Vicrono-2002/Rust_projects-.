//Building a simple cards game using axum
//It is the first lesson to really understand how axum works


#![allow(warnings)]

use axum::{routing ::{get,post},Json,Router};// Import axum,router and json
use serde ::{Deserialize,Serialize};//serialize and deserialize
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main(){

    //Start with the routing
    let app = Router:: new()
              .route("/health",get(health))
              .route("/game/new",post(new_game));

    //followed by the  starting of the server
 let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
 println!("Server running on {}", addr);

 //maintain the server connection
 let listener = TcpListener::bind(addr).await.unwrap();
 axum::serve(listener, app).await.unwrap()
}

//Check if the system is ok
async fn health()->&'static str{
    "OK"
}
//and ofcoz the game
#[derive(Serialize)]
struct GameState
{
    game_id: String,
    message: String,

}
//-> means return
//async means to  allow closing and opening 
async fn new_game()->Json<GameState>{
    Json(GameState{
        game_id:"game_1".to_string(),
        message: "New card Game created ".to_string(),
    })

}

