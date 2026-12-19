use axum::{Router, extract::State, response::Json, routing::post};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};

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
    telegram_api_base: String,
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
    let api_base = state.telegram_api_base;

    tokio::spawn(async move {
        let url = format!("{}{}/sendMessage", api_base, token);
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
        telegram_api_base: TELEGRAM_API_BASE.to_string(),
    };

    // build our application with a single route
    let app = build_app(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/webhook", post(post_webhook))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn payload(title: Option<&str>, message: Option<&str>, environment: Option<&str>) -> Payload {
        Payload {
            rule: "TEST_RULE".into(),
            project_id: 10,
            issue_id: 1,
            event_id: 2,
            level: Some("WARNING".into()),
            title: title.map(Into::into),
            timestamp: None,
            message: message.map(Into::into),
            environment: environment.map(Into::into),
        }
    }

    #[test]
    fn prepare_data_formats_all_fields() {
        let data = prepare_data(payload(Some("TITLE"), Some("BODY"), Some("PROD")));
        assert_eq!(data, "we got event here: project_id: 10 TITLE BODY on PROD");
    }

    #[test]
    fn prepare_data_falls_back_for_missing_fields() {
        let data = prepare_data(payload(None, None, None));
        assert_eq!(data, "we got event here: project_id: 10   on unknown");
    }

    fn test_app(api_base: String) -> Router {
        build_app(AppState {
            http_client: reqwest::Client::new(),
            telegram_bot_token: "TEST_TOKEN".into(),
            telegram_chat_id: "42".into(),
            telegram_api_base: api_base,
        })
    }

    #[tokio::test]
    async fn webhook_forwards_payload_to_telegram() {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<serde_json::Value>(1);
        let telegram = Router::new().route(
            "/bot{token}/sendMessage",
            post(move |Json(body): Json<serde_json::Value>| {
                let tx = tx.clone();
                async move {
                    let _ = tx.send(body).await;
                    StatusCode::OK
                }
            }),
        );
        let tg_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tg_addr = tg_listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(tg_listener, telegram).await.unwrap();
        });

        let app = test_app(format!("http://{tg_addr}/bot"));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let response = reqwest::Client::new()
            .post(format!("http://{addr}/webhook"))
            .json(&serde_json::json!({
                "rule": "TEST_RULE",
                "project_id": 10,
                "issue_id": 1,
                "event_id": 2,
                "title": "TITLE",
                "message": "BODY",
                "environment": "PROD"
            }))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);

        let body = tokio::time::timeout(Duration::from_secs(5), rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(body["chat_id"], "42");
        assert_eq!(
            body["text"],
            "we got event here: project_id: 10 TITLE BODY on PROD"
        );
    }

    #[tokio::test]
    async fn webhook_rejects_invalid_payload() {
        let app = test_app("http://127.0.0.1:1/bot".into());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let response = reqwest::Client::new()
            .post(format!("http://{addr}/webhook"))
            .json(&serde_json::json!({"rule": "TEST_RULE"}))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::UNPROCESSABLE_ENTITY);
    }
}
