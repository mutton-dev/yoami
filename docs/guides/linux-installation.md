# Linux (Ubuntu) インストールガイド

## 動作確認環境

- Ubuntu 22.04 LTS / 24.04 LTS
- Rust stable (1.75+)

## インストール手順

### 1. 依存パッケージ

```bash
sudo apt-get update
sudo apt-get install -y pkg-config libssl-dev
```

### 2. ビルド

```bash
git clone https://github.com/yoami-project/yoami
cd yoami
cargo build --release
sudo install -m 755 target/release/p2p /usr/local/bin/p2p
```

### 3. 初期化

```bash
p2p init
# 出力: Initialized at ~/.yoami/
# Ed25519 keypair generated
# Fingerprint: word1-word2-word3-word4
```

### 4. systemd ユーザーサービス登録

```bash
p2p daemon install-service
# ~/.config/systemd/user/p2p-daemon.service を生成

systemctl --user enable p2p-daemon
systemctl --user start p2p-daemon
systemctl --user status p2p-daemon
```

### 5. 動作確認

```bash
p2p status
# {"status": "running", "peer_id": "12D3Koo...", "connected_peers": 0}
```

## systemd ユニットファイル（参考）

```ini
[Unit]
Description=Yoami P2P Daemon
After=network.target

[Service]
Type=simple
ExecStart=/usr/local/bin/p2p-daemon
Restart=on-failure
RestartSec=5
Environment=YOAMI_TELEMETRY_ENABLED=0

[Install]
WantedBy=default.target
```

## トラブルシューティング

| 症状 | 対処 |
|---|---|
| `pkg-config not found` | `sudo apt-get install pkg-config` |
| `libssl not found` | `sudo apt-get install libssl-dev` |
| mDNS が動作しない | `sudo ufw allow 5353/udp` でファイアウォール確認 |
| ソケット接続エラー | `systemctl --user restart p2p-daemon` |
| テレメトリを無効化したい | `export YOAMI_TELEMETRY_ENABLED=0`（デフォルトで無効） |
