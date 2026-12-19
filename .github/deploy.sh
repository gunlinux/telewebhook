#!/bin/bash
# =============================================================================
# telewebhook — deploy the Docker image from Docker Hub.
#
# Runs ON time.gunlinux.ru, invoked by .github/workflows/deploy.yml over SSH with
# DEPLOY_TAG=<commit short SHA> exported. The image is built and pushed in CI
# (public repo gunlinuxloki/telewebhook — no docker login needed here); this
# script installs the systemd unit with the tag baked in (the unit pulls the
# image and runs it) and restarts the service. Idempotent: safe to re-run.
# =============================================================================
set -euo pipefail

REPO_DIR="/home/loki/telewebhook"
BRANCH="main"
IMAGE="gunlinuxloki/telewebhook"
NEW_UNIT="telewebhook"

cd "$REPO_DIR" || exit 1

TAG="${DEPLOY_TAG:?DEPLOY_TAG is required (commit short SHA)}"

git remote set-url origin git@github.com:gunlinux/telewebhook.git

# --- 1. Pull the deployed commit ----------------------------------------------
git fetch --all
git reset --hard "origin/$BRANCH"

if [ ! -f .env ]; then
    echo "ERROR: $REPO_DIR/.env is missing (TELEGRAM_BOT_TOKEN, TELEGRAM_CHAT_ID) — refusing to deploy." >&2
    exit 1
fi

# docker --env-file does NOT strip quotes (unlike systemd EnvironmentFile);
# normalize any remaining KEY="value" lines so the container gets clean env.
sed -i -E 's/^([A-Z_]+)="(.*)"$/\1=\2/' .env || true

# --- 2. Install the unit with the commit-hash tag baked in --------------------
sed -e "s|@IMAGE_TAG@|$TAG|g" deploy/telewebhook.service \
    | sudo tee "/etc/systemd/system/$NEW_UNIT.service" >/dev/null
sudo systemctl daemon-reload

# --- 3. Start/update the service ---------------------------------------------
sudo systemctl enable --now "$NEW_UNIT"

CURRENT="$(docker inspect --format '{{.Config.Image}}' "$NEW_UNIT" 2>/dev/null || true)"
if [ "$CURRENT" != "$IMAGE:$TAG" ]; then
    sudo systemctl restart "$NEW_UNIT"
fi

echo "Deployment completed: $IMAGE:$TAG"
