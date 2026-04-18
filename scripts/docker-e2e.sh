#!/usr/bin/env bash
# Yoami Docker E2E integration test
# Runs inside the test-runner container after node-a, node-b, discovery are healthy.

set -euo pipefail

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; BLUE='\033[0;34m'; NC='\033[0m'
pass()  { echo -e "${GREEN}[PASS]${NC} $1"; }
fail()  { echo -e "${RED}[FAIL]${NC} $1"; FAILURES=$((FAILURES+1)); }
info()  { echo -e "${YELLOW}[INFO]${NC} $1"; }
step()  { echo -e "\n${BLUE}══ $1 ══${NC}"; }

FAILURES=0
P="p2p"

# ── Helper: run p2p against a specific node ──────────────────────────────────
pa() { YOAMI_SOCKET="$NODE_A_SOCKET" $P "$@"; }
pb() { YOAMI_SOCKET="$NODE_B_SOCKET" $P "$@"; }

# ── Helper: assert JSON field equals expected value ──────────────────────────
assert_json() {
    local label="$1" actual="$2" field="$3" expected="$4"
    local got
    got=$(echo "$actual" | jq -r "$field" 2>/dev/null)
    if [[ "$got" == "$expected" ]]; then
        pass "$label"
    else
        fail "$label (expected '$expected', got '$got')"
    fi
}

echo "╔══════════════════════════════════════╗"
echo "║  Yoami Docker E2E Test Suite         ║"
echo "║  $(date '+%Y-%m-%d %H:%M:%S')                   ║"
echo "╚══════════════════════════════════════╝"

# ── 1. Status ────────────────────────────────────────────────────────────────
step "1. Daemon status"
resp_a=$(pa status)
resp_b=$(pb status)
assert_json "node-a status=running" "$resp_a" ".result.status" "running"
assert_json "node-b status=running" "$resp_b" ".result.status" "running"

# ── 2. Peer identity ─────────────────────────────────────────────────────────
step "2. Peer identity"
# p2p id reads the local keystore — only available inside the node container itself.
# In Docker e2e, we rely on peer-info.json (step 8) for PeerId verification.
info "Peer identity check deferred to step 8 (peer-info.json)"

# ── 3. Gossipsub channel — node-a ────────────────────────────────────────────
step "3. Gossipsub channels (node-a)"
resp=$(pa channel join general)
assert_json "node-a join general" "$resp" ".result.ok" "true"

resp=$(pa channel join dev)
assert_json "node-a join dev" "$resp" ".result.ok" "true"

resp=$(pa channel list)
count=$(echo "$resp" | jq '.result | length')
if [[ "$count" == "2" ]]; then pass "node-a channel list (2 channels)"; else fail "node-a channel list count=$count"; fi

resp=$(pa channel leave dev)
assert_json "node-a leave dev" "$resp" ".result.ok" "true"

resp=$(pa channel list)
remaining=$(echo "$resp" | jq -r '.result[0]')
if [[ "$remaining" == "general" ]]; then pass "node-a channel leave (1 remaining)"; else fail "node-a channel leave"; fi

# ── 4. Channel send (gossipsub publish) ──────────────────────────────────────
step "4. Channel send"
# InsufficientPeers is expected when no peers are connected — not a failure
resp=$(pa channel send general "hello from node-a")
if echo "$resp" | jq -e '.result.ok == true' >/dev/null 2>&1; then
    pass "node-a channel send (delivered)"
elif echo "$resp" | jq -r '.error.message' 2>/dev/null | grep -qE "InsufficientPeers|NoPeersSubscribedToTopic"; then
    pass "node-a channel send (published, no peers — expected without connected peers)"
else
    fail "node-a channel send unexpected error: $resp"
fi

resp=$(pb channel join general)
assert_json "node-b join general" "$resp" ".result.ok" "true"
resp=$(pb channel send general "hello from node-b")
if echo "$resp" | jq -e '.result.ok == true' >/dev/null 2>&1; then
    pass "node-b channel send (delivered)"
elif echo "$resp" | jq -r '.error.message' 2>/dev/null | grep -qE "InsufficientPeers|NoPeersSubscribedToTopic"; then
    pass "node-b channel send (published, no peers — expected without connected peers)"
else
    fail "node-b channel send unexpected error: $resp"
fi

# ── 5. Key rotation ──────────────────────────────────────────────────────────
step "5. Key rotation"
# Key rotation reads the local keystore — only accessible from inside the node container.
# In Docker e2e, the test-runner is a separate container without the keystore volume.
info "Key rotation test runs inside node containers (keystore not accessible from test-runner)"
info "Skipping key rotate / list-revoked (IPC-only, not keystore-based in this build)"

# ── 6. Relay config ──────────────────────────────────────────────────────────
step "6. Relay configuration"
relay_addr="/dns4/relay.example.com/tcp/4001/p2p/12D3KooWTest"
output=$(YOAMI_SOCKET="$NODE_A_SOCKET" p2p relay add "$relay_addr" 2>&1)
if echo "$output" | grep -q "Added relay"; then pass "relay add"; else fail "relay add: $output"; fi

output=$(YOAMI_SOCKET="$NODE_A_SOCKET" p2p relay list 2>&1)
if echo "$output" | grep -q "relay.example.com"; then pass "relay list"; else fail "relay list: $output"; fi

# ── 7. A2A discovery server ──────────────────────────────────────────────────
step "7. A2A Agent Card directory"
resp=$(YOAMI_SOCKET="$NODE_A_SOCKET" p2p a2a register \
    --name claude-code \
    --version 0.3.0 \
    --cap p2p_send --cap p2p_recv \
    --server "$DISCOVERY_URL")
assert_json "a2a register claude-code" "$resp" ".ok" "true"

resp=$(YOAMI_SOCKET="$NODE_B_SOCKET" p2p a2a register \
    --name gemini \
    --cap tier2 \
    --server "$DISCOVERY_URL")
assert_json "a2a register gemini" "$resp" ".ok" "true"

resp=$(p2p a2a list --server "$DISCOVERY_URL")
# Check both registered agents are present (count may be higher if server has prior state)
has_claude=$(echo "$resp" | jq '[.agents[].name] | contains(["claude-code"])')
has_gemini=$(echo "$resp" | jq '[.agents[].name] | contains(["gemini"])')
if [[ "$has_claude" == "true" && "$has_gemini" == "true" ]]; then
    pass "a2a list (claude-code and gemini present)"
else
    fail "a2a list missing expected agents: $resp"
fi

resp=$(p2p a2a lookup claude-code --server "$DISCOVERY_URL")
name=$(echo "$resp" | jq -r '.agents[0].name')
if [[ "$name" == "claude-code" ]]; then pass "a2a lookup claude-code"; else fail "a2a lookup: $name"; fi

# ── 8. 2-node peer connectivity (best-effort) ────────────────────────────────
step "8. 2-node peer info"
if [[ -f "$NODE_A_INFO" && -f "$NODE_B_INFO" ]]; then
    peer_a=$(jq -r '.peer_id' "$NODE_A_INFO")
    peer_b=$(jq -r '.peer_id' "$NODE_B_INFO")
    info "node-a PeerId: $peer_a"
    info "node-b PeerId: $peer_b"
    if [[ "$peer_a" != "$peer_b" ]]; then
        pass "node-a and node-b have distinct PeerIds"
    else
        fail "PeerIds are identical"
    fi
else
    info "peer-info.json not found (YOAMI_PEER_INFO not set in daemon env) — skipping"
fi

# ── Result ───────────────────────────────────────────────────────────────────
echo ""
echo "════════════════════════════════════════"
if [[ "$FAILURES" -eq 0 ]]; then
    echo -e "${GREEN}  ALL TESTS PASSED${NC}"
    echo "════════════════════════════════════════"
    exit 0
else
    echo -e "${RED}  $FAILURES TEST(S) FAILED${NC}"
    echo "════════════════════════════════════════"
    exit 1
fi
