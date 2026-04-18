#!/bin/bash
set -euo pipefail

# Oracle Cloud Always Free VM セットアップスクリプト
# Ubuntu 22.04 ARM (A1 Flex) 向け

DOMAIN_CLOUD="cloud.yoami.net"
DOMAIN_DISCOVERY="discovery.yoami.net"
DOMAIN_RELAY="relay.yoami.net"
DOMAIN_STATUS="status.yoami.net"
EMAIL="ron.kovic.0704@gmail.com"

echo "=== 1. システム更新 ==="
sudo apt-get update -qq && sudo apt-get upgrade -y -qq

echo "=== 2. Docker インストール ==="
if ! command -v docker &>/dev/null; then
    curl -fsSL https://get.docker.com | sh
    sudo usermod -aG docker "$USER"
    echo "Docker installed. Re-login or run: newgrp docker"
fi

if ! command -v docker-compose &>/dev/null; then
    sudo apt-get install -y docker-compose-plugin
fi

echo "=== 3. ファイアウォール設定 ==="
sudo iptables -I INPUT -p tcp --dport 80   -j ACCEPT
sudo iptables -I INPUT -p tcp --dport 443  -j ACCEPT
sudo iptables -I INPUT -p tcp --dport 4545 -j ACCEPT
# iptables-persistent で永続化
sudo apt-get install -y iptables-persistent
sudo netfilter-persistent save

echo "=== 4. リポジトリ取得 ==="
mkdir -p ~/workspace
cd ~/workspace
[ -d Yoami ]       || git clone https://github.com/YOUR_ORG/Yoami.git
[ -d yoami-cloud ] || git clone https://github.com/YOUR_ORG/yoami-cloud.git

echo "=== 5. 環境変数設定 ==="
DEPLOY_DIR=~/workspace/Yoami/deploy/oracle-cloud
cd "$DEPLOY_DIR"

if [ ! -f .env ]; then
    cp .env.example .env
    JWT_SECRET=$(openssl rand -hex 32)
    sed -i "s/your-strong-random-secret-here/$JWT_SECRET/" .env
    echo ".env created. Stripe keys must be set manually: nano .env"
fi

echo "=== 6. SSL 証明書取得（ドメインが先に A レコード設定済みであること）==="
# nginx を一時起動して certbot を実行
docker compose up -d nginx

for DOMAIN in "$DOMAIN_CLOUD" "$DOMAIN_DISCOVERY" "$DOMAIN_RELAY" "$DOMAIN_STATUS"; do
    docker run --rm \
        -v "$(pwd)/certbot-www:/var/www/certbot" \
        -v "$(pwd)/certbot-certs:/etc/letsencrypt" \
        certbot/certbot certonly \
        --webroot -w /var/www/certbot \
        --email "$EMAIL" --agree-tos --no-eff-email \
        -d "$DOMAIN" || echo "WARNING: cert for $DOMAIN failed"
done

echo "=== 7. 全サービス起動 ==="
docker compose up -d --build

echo ""
echo "=== 完了 ==="
echo "cloud API:   https://$DOMAIN_CLOUD/health"
echo "discovery:   https://$DOMAIN_DISCOVERY/health"
echo "relay:       https://$DOMAIN_RELAY/health"
echo "status page: https://$DOMAIN_STATUS"
echo ""
echo "Oracle Cloud Security List で TCP 4545 を開放すること"
echo "  Networking → Virtual Cloud Networks → Security Lists → Ingress Rules"
