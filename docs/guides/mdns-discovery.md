# mDNS 自動検出ガイド

Yoami Phase 1b では、同一 LAN 内のピアを mDNS (Multicast DNS) で自動検出します。

## 仕組み

1. デーモン起動時に `_yoami._tcp.local.` サービスを LAN にアナウンス
2. 同じ LAN 上の Yoami デーモンがアナウンスを受信
3. 発見されたピアは **Pending** 状態でキューに追加
4. ユーザーがフィンガープリントを確認して `approve` するまで通信不可

```
[デーモン A] --mDNS announce--> [デーモン B]
                                      |
                              peer-A → Pending キュー
```

## 手順

### 1. デーモン起動

```bash
p2p daemon start
```

### 2. 自分のフィンガープリントを確認

```bash
p2p id --words
# 出力例: alpha-bravo-charlie-delta
```

### 3. Pending ピアを確認

```bash
p2p peer pending
# 出力例:
# {
#   "peers": [
#     {"peer_id": "12D3Koo...", "name": "alice-macbook", "fingerprint": "echo-foxtrot-golf-hotel"}
#   ]
# }
```

### 4. フィンガープリントを帯域外で照合

相手に `p2p id --words` を実行してもらい、表示されたフィンガープリントを電話・メッセージ等で確認。

### 5. 承認

```bash
p2p peer approve 12D3KooW...
```

### 6. 通信開始

```bash
p2p send --to 12D3KooW... "こんにちは"
```

## セキュリティ注意事項

- **mDNS は LAN 内のみ** — WAN 越えには Phase 3 の Circuit Relay を使用
- **approve 前は通信不可** — deny-by-default を維持
- **Blocked ピアは再承認不可** — `p2p peer block` の実行は慎重に
- フィンガープリント照合はかならず帯域外（電話等）で行うこと（TOFU モデル）
