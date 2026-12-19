use axum::{Router, extract::State, response::Json, routing::post};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json;
use tracing;

//const TELEGRAM_API_BASE: &'static str = "https://api.telegram.org/bot";
const TELEGRAM_API_BASE: &str = "https://api.telegram.org/bot";

#[derive(Serialize, Deserialize, Debug)]
struct Payload {
    rule: String,
    project_id: i64,
    issue_id: i64,
    event_id: i64,
    level: Option<String>,
    title: Option<String>,
    timestamp: Option<serde_json::Value>,
    message: Option<String>,
    environment: Option<String>,
}

#[derive(Clone)]
struct AppState {
    http_client: reqwest::Client,
    telegram_bot_token: String,
    telegram_chat_id: String,
}

/*
async fn send_message(message) {
    /*
    response = requests.post(
        url='https://api.telegram.org/bot{0}/{1}'.format(token, method),
        data={'chat_id': 12345, 'text': 'hello friend'}
    ).json()
    */

    let body = reqwest::post("https://www.rust-lang.org")
        .await?
        .text()
        .await?;
    }
}
*/

fn prepare_data(payload: Payload) -> String {
    format!(
        "we got event here: project_id: {} {} {} on {}",
        payload.project_id,
        payload.title.unwrap_or("".to_string()),
        payload.message.unwrap_or("".to_string()),
        payload.environment.unwrap_or("unknown".to_string()),
    )
}

async fn post_webhook(State(state): State<AppState>, Json(payload): Json<Payload>) -> StatusCode {
    // <serde_json::Value>)  {
    let message = prepare_data(payload);
    // ok
    let client = state.http_client;
    let token = state.telegram_bot_token;
    let chat_id = state.telegram_chat_id;

    tokio::spawn(async move {
        let url = format!("{}{}/sendMessage", TELEGRAM_API_BASE, token);
        let result = client
            .post(url)
            .json(&serde_json::json!({
                "chat_id": chat_id,
                "text": message,
                "parse_mode": "HTML"
            }))
            .send()
            .await;
        match result {
            Ok(response) if response.status().is_success() => {
                tracing::info!("Telegram notification sended");
            }
            Ok(response) => {
                tracing::error!("telegram returned status: {}", response.status())
            }
            Err(err) => {
                tracing::error!("Telegram request failed {}", err);
            }
        }
    });
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let state = AppState {
        http_client: reqwest::Client::new(),
        telegram_bot_token: std::env::var("TELEGRAM_BOT_TOKEN").expect("set telegram token"),
        telegram_chat_id: std::env::var("TELEGRAM_CHAT_ID").expect("set telegram chat_id"),
    };

    // build our application with a single route
    let app = Router::new()
        .route("/webhook", post(post_webhook))
        .with_state(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
