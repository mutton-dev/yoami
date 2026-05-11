#!/bin/bash
set -euo pipefail

# Oracle Cloud Always Free VM — relay のみセットアップ
# Ubuntu 22.04 ARM (A1 Flex) 向け

DOMAIN_RELAY="relay.yoami.net"
EMAIL="ron.kovic.0704@gmail.com"

echo "=== 1. システム更新 ==="
sudo apt-get update -qq && sudo apt-get upgrade -y -qq

echo "=== 2. Docker インストール ==="
if ! command -v docker &>/dev/null; then
    curl -fsSL https://get.docker.com | sh
    sudo usermod -aG docker "$USER"
    newgrp docker
fi

echo "=== 3. ファイアウォール設定 ==="
sudo iptables -I INPUT -p tcp --dport 80   -j ACCEPT
sudo iptables -I INPUT -p tcp --dport 443  -j ACCEPT
sudo iptables -I INPUT -p tcp --dport 4545 -j ACCEPT
sudo apt-get install -y -qq iptables-persistent
sudo netfilter-persistent save

echo "=== 4. リポジトリ取得 ==="
mkdir -p ~/workspace
cd ~/workspace
[ -d Yoami ] || git clone https://github.com/mutton-dev/yoami.git Yoami

DEPLOY_DIR=~/workspace/Yoami/deploy/oracle-cloud
cd "$DEPLOY_DIR"

echo "=== 5. SSL 証明書取得（DNS A レコードが先に設定済みであること）==="
docker compose up -d nginx

docker run --rm \
    -v "$DEPLOY_DIR/certbot-www:/var/www/certbot" \
    -v "$DEPLOY_DIR/certbot-certs:/etc/letsencrypt" \
    certbot/certbot certonly \
    --webroot -w /var/www/certbot \
    --email "$EMAIL" --agree-tos --no-eff-email \
    -d "$DOMAIN_RELAY"

echo "=== 6. relay 起動 ==="
docker compose up -d --build

echo ""
echo "=== 完了 ==="
echo "relay health: https://$DOMAIN_RELAY/health"
echo "libp2p addr:  /dns4/$DOMAIN_RELAY/tcp/4545/p2p/<PeerID>"
echo ""
echo "Oracle Cloud VCN Security List で TCP 4545 を開放すること"
echo "  Networking → Virtual Cloud Networks → Security Lists → Ingress Rules"
