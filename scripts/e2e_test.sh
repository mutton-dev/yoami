#!/usr/bin/env bash
# Yoami Phase 1 E2E Test Script
# Prerequisites: 2 macOS machines on the same LAN, both with p2p and p2p-daemon installed.
# Run this script on PC-A and follow the prompts interactively.

set -e

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

pass() { echo -e "${GREEN}[PASS]${NC} $1"; }
info() { echo -e "${YELLOW}[INFO]${NC} $1"; }
step() { echo -e "\n=== Step $1: $2 ==="; }

echo "============================================"
echo "  Yoami Phase 1 — E2E Test Script"
echo "  実施日: $(date '+%Y-%m-%d %H:%M')"
echo "============================================"

step 1 "Initialize on both machines"
info "[PC-A] \$ p2p init"
info "[PC-B] \$ p2p init"
echo "両マシンで初期化完了後、Enterを押してください"
read -r

step 2 "Confirm local peer IDs and fingerprints"
info "[PC-A] \$ p2p id"
info "[PC-A] \$ p2p id --words   # 4語フィンガープリントを記録"
info "[PC-B] \$ p2p id"
info "[PC-B] \$ p2p id --words   # 4語フィンガープリントを記録"
echo "フィンガープリントを記録後、Enterを押してください"
read -r

step 3 "Start daemons on both machines"
info "[PC-A] \$ p2p-daemon &"
info "[PC-B] \$ p2p-daemon &"
echo "Daemonが起動したことを確認後、Enterを押してください"
read -r

step 4 "Cross-add peers"
info "[PC-A] \$ p2p peer add bob <PC-B-peer-id> --addr /ip4/<PC-B-IP>/tcp/5000 --accept-fingerprint <PC-B-4-words>"
info "[PC-B] \$ p2p peer add alice <PC-A-peer-id> --addr /ip4/<PC-A-IP>/tcp/5000 --accept-fingerprint <PC-A-4-words>"
echo "両方向のピア追加完了後、Enterを押してください"
read -r

step 5 "Send message A→B and verify delivery"
info "[PC-A] \$ p2p send bob 'hello from Alice'"
info "[PC-B] \$ p2p recv   # → aliceからのメッセージが表示されるはず"
echo "PC-Bで受信確認できた場合、'y'を入力してください: "
read -r ans
if [[ "$ans" == "y" ]]; then
    pass "メッセージ配送 < 1秒（LAN）"
else
    echo -e "${RED}[FAIL]${NC} メッセージ未受信"
fi

step 6 "Send message B→A and verify delivery"
info "[PC-B] \$ p2p send alice 'hello from Bob'"
info "[PC-A] \$ p2p recv   # → bobからのメッセージが表示されるはず"
echo "PC-Aで受信確認できた場合、'y'を入力してください: "
read -r ans
if [[ "$ans" == "y" ]]; then
    pass "双方向通信"
else
    echo -e "${RED}[FAIL]${NC} 逆方向メッセージ未受信"
fi

step 7 "Replay attack rejection test"
info "同じ message_id を再送してデーモンが拒否することを確認"
info "[PC-A] 同一メッセージを手動で再送またはデバッグAPIで再テスト"
echo "Replay拒否を確認できた場合、'y'を入力してください: "
read -r ans
if [[ "$ans" == "y" ]]; then
    pass "Replay attack 拒否"
else
    echo -e "${RED}[FAIL]${NC} Replay が受け入れられた（問題あり）"
fi

step 8 "Unknown peer rejection test"
info "Allowlistに存在しないpeer-idから接続を試みる"
info "[外部] 未知のpeer-idで接続 → 拒否されることを確認"
echo "未知ピア拒否を確認できた場合、'y'を入力してください: "
read -r ans
if [[ "$ans" == "y" ]]; then
    pass "未知ピア拒否"
else
    echo -e "${RED}[FAIL]${NC} 未知ピアが接続できた（問題あり）"
fi

echo ""
echo "============================================"
echo "  Yoami Phase 1 E2E テスト完了"
echo "  docs/test-report-phase1.md に結果を記録してください"
echo "============================================"
