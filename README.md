# telewebhook

Minimal Axum webhook that forwards Sentry-style event payloads to Telegram.

```
Sentry ─► POST https://webhook.gunlinux.ru:8443/webhook ─► telewebhook ─► Telegram Bot API (sendMessage)
```

## Configuration

- `TELEGRAM_BOT_TOKEN` — Telegram bot token
- `TELEGRAM_CHAT_ID` — target user/group chat id

## Endpoint

`POST /webhook` with JSON body:

```json
{
  "rule": "SOME_RULE",
  "project_id": 10,
  "issue_id": 1,
  "event_id": 1,
  "level": "WARNING",
  "title": "SOME ISSUES",
  "message": "ALARM CALL 911",
  "environment": "PROD",
  "timestamp": "1734600000"
}
```

## Run

```bash
cargo run
# listens on 0.0.0.0:3000
```

## Development

```bash
make lint
make test
make build
```

## Deployment

GitHub Actions (`ci` → `Deploy to Server`) builds `gunlinuxloki/telewebhook:<sha7>`, pushes it to
Docker Hub, then runs `.github/deploy.sh` on `time.gunlinux.ru` (`telewebhook.service`, env file
`/home/loki/telewebhook/.env`, container bound to `127.0.0.1:6022`). Nginx on `time.gunlinux.ru`
serves `https://webhook.gunlinux.ru:8443/webhook` (port 443 is used by 3x-ui) behind the IP
whitelist in `/etc/nginx/snippets/allowed-ips.conf`.
