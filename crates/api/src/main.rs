use axum::{
    routing::{get,post},
    Router,
    Json,
};
use bcrypt::DEFAULT_COST;
use jsonwebtoken::{EncodingKey, Header, encode};
use sqlx::{Pool,Postgres};
use serde::{Deserialize,Serialize};
use axum::extract::State;
use dotenvy::{self, dotenv};
use std::env;
use db::{connect_db, users::{create_users, find_users_by_email}};

#[derive(Deserialize,Clone,Debug)]
pub struct SignUpRequest{
    email : String,
    password : String
}

#[derive(Serialize)]
pub struct SignUpOutput{
    message: String,
     token : String,
}

#[derive(Clone)]
struct AppState{
    db : Pool<Postgres>
}

#[tokio::main]

async fn main() {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL").unwrap();
    let pool = connect_db(&db_url).await;

    let state = AppState {
        db: pool,
    };

    let app = Router::new()
                    .route("/health", get(|| async {"Hello"}))
                    .route("/signup",post(signup))
                    .with_state(state);
    let listner = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listner, app).await.unwrap();
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenPayload{
    user_id : uuid::Uuid,
    email : String,
}
async fn signup(State(state):State<AppState>,Json(payload):Json<SignUpRequest>)->Json<SignUpOutput>{
    let jwt_secret = env::var("JWT_SECRET").unwrap();
    // check users exist in database 
    let user_exist  = find_users_by_email(&state.db, &payload.email).await.unwrap();

   if user_exist.is_some() {
    return Json(SignUpOutput {
        token: String::new(),
        message: "User already exists".to_string(),
    });
}

    let hassed_password = bcrypt::hash(&payload.password, DEFAULT_COST).unwrap();
    
    let users = create_users(&state.db, &payload.email, &hassed_password).await.unwrap();
    let token_payload = TokenPayload{
        user_id : users.id,
        email:payload.email,
    };

    let token = encode(&Header::default(), &token_payload, &EncodingKey::from_secret(jwt_secret.as_ref()));


    let o = SignUpOutput{
        message : "User SignUp SucessFully".to_string(),
        token : token.unwrap(),
    };

    Json(o)
}