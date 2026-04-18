# Yoami Protocol Specification

**Version**: 0.3.0  
**Status**: Draft  
**License**: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)  
**Authors**: Yoami Project Contributors

---

## 1. Overview

Yoami is a P2P communication protocol for AI agent-to-agent messaging. It is built on [libp2p](https://libp2p.io/) and adds an application-layer message format with cryptographic signing, freshness enforcement, and a structured A2A agent discovery mechanism.

Protocol stack (bottom to top):

```
┌─────────────────────────────────────────────────────┐
│  Application Layer: Message / AgentCard / File      │
├─────────────────────────────────────────────────────┤
│  Request-Response + Gossipsub (libp2p protocols)    │
├─────────────────────────────────────────────────────┤
│  Stream Multiplexing: yamux                         │
├─────────────────────────────────────────────────────┤
│  Encryption: Noise XX (libp2p-noise)                │
├─────────────────────────────────────────────────────┤
│  Transport: TCP / QUIC / WebSocket                  │
└─────────────────────────────────────────────────────┘
```

---

## 2. Transport

### Supported Transports

| Transport | Multiaddr example | Notes |
|---|---|---|
| TCP | `/ip4/0.0.0.0/tcp/5000` | Primary; all platforms |
| QUIC | `/ip4/0.0.0.0/udp/5001/quic-v1` | Optional; reduces latency |
| WebSocket | `/ip4/0.0.0.0/tcp/5002/ws` | Browser / WAN bridge |

### WAN: Circuit Relay v2

When direct connection is not possible (NAT / firewall), Yoami uses [libp2p Circuit Relay v2](https://github.com/libp2p/specs/tree/master/relay) with DCUtR (Direct Connection Upgrade through Relay) for hole-punching.

Relay multiaddr format:
```
/dns4/<relay-host>/tcp/<port>/p2p/<relay-peer-id>
```

### mDNS Discovery

On LANs, Yoami announces itself via mDNS using the service type `_yoami._tcp.local.`. Discovered peers enter `Pending` state (deny-by-default) until explicitly approved.

---

## 3. Encryption & Identity

### Noise XX Handshake

All connections use [Noise XX](https://noiseprotocol.org/noise.html#handshake-patterns) as provided by `libp2p-noise`. The handshake authenticates both parties using their Ed25519 identity keys before any application data is exchanged.

### PeerId

Each node's identity is an Ed25519 keypair. The `PeerId` is the SHA-256 multihash of the public key, encoded in base58 (libp2p standard):

```
12D3KooW...  (base58-encoded SHA-256 multihash of Ed25519 public key)
```

### Fingerprint

For TOFU (Trust On First Use) verification, the 32-byte public key is encoded as 4 English words from a deterministic wordlist:

```
alpha-bravo-charlie-delta
```

Users compare fingerprints out-of-band (voice, QR code, etc.) before approving a peer.

### Key Storage

Keys are stored in the OS-native secret store:
- **macOS**: Keychain (`com.yoami.keypair`)
- **Linux**: Secret Service / plaintext fallback at `~/.local/share/yoami/keypair.json`

---

## 4. Message Format

### Schema

```json
{
  "message_id": "<uuid-v4>",
  "message_type": "text" | "ack" | "file",
  "from_peer_id": "<base58-peer-id>",
  "to_peer_id": "<base58-peer-id>",
  "created_at": 1713400000,
  "payload": {
    "text": "<string or null>",
    "file_name": "<string or null>",
    "file_hash": "<hex-sha256 or null>",
    "ack_message_id": "<uuid or null>"
  },
  "signature": "<base64-url-encoded Ed25519 signature>"
}
```

### Serialization

Messages are serialized as UTF-8 JSON. The **signable form** is canonical JSON per [JCS (RFC 8785)](https://www.rfc-editor.org/rfc/rfc8785) with the `signature` field removed. This ensures deterministic byte ordering across platforms.

### Signature

The `signature` field contains the Base64 (standard, with padding) Ed25519 signature over the JCS-serialized signable form.

---

## 5. Validation Pipeline

Incoming messages are validated in this order. Any failure aborts processing.

```
① Signature     verify Ed25519 sig against sender's registered public key
② Freshness     |now - created_at| ≤ 300 s (±5 minutes)
③ Dedup         message_id not seen in the 24-hour sliding window
④ Allowlist     from_peer_id is in Approved state
```

Rejection reason codes (JSON-RPC error field):

| Code | Meaning |
|---|---|
| `InvalidSignature` | Ed25519 verification failed |
| `StaleMessage` | Timestamp outside ±5-minute window |
| `DuplicateMessage` | `message_id` already seen |
| `PeerNotAllowed` | Sender not in allowlist |
| `MessageTooLarge` | Payload exceeds 1 MiB |

---

## 6. Pubsub Channels

Yoami uses [libp2p Gossipsub](https://github.com/libp2p/specs/tree/master/pubsub/gossipsub) for multi-party channel messaging.

### Topic Naming

```
yoami/channel/<channel-name>
```

Examples: `yoami/channel/general`, `yoami/channel/dev`

### Channel Operations

```
join    subscribe to topic
leave   unsubscribe from topic
send    publish message to all topic subscribers
list    list currently subscribed topics
```

Messages published to channels are plain UTF-8 strings (not the signed `Message` schema — gossipsub provides its own message ID and origin tracking).

---

## 7. File Transfer

### Chunked Transfer Protocol

Files are transferred using the libp2p `request-response` protocol with the following flow:

```
Sender                          Receiver
  │  FileOffer { name, size, hash }  │
  │ ────────────────────────────────►│
  │                                  │ (user acceptance required)
  │  FileAccept { transfer_id }      │
  │ ◄────────────────────────────────│
  │  FileChunk { seq, data }  ×N     │
  │ ────────────────────────────────►│
  │  FileComplete { hash }           │
  │ ────────────────────────────────►│
  │                                  │ verify SHA-256
```

### Parameters

| Parameter | Value |
|---|---|
| Chunk size | 256 KiB (262,144 bytes) |
| Max file size | Uncapped (chunked streaming) |
| Integrity check | SHA-256 over reassembled file |
| Hash encoding | Lowercase hex (64 chars) |

---

## 8. A2A Discovery

The A2A (Agent-to-Agent) discovery service allows agents to register themselves and look up other agents by name or capability.

### AgentCard Schema

```json
{
  "agent_id": "<uuid-v4>",
  "name": "claude-code",
  "peer_id": "<base58-peer-id>",
  "version": "0.3.0",
  "capabilities": ["p2p_send", "p2p_recv", "file_transfer"],
  "endpoint": "/ip4/1.2.3.4/tcp/5000",
  "registered_at": 1713400000
}
```

### HTTP Endpoints (discovery-server)

Default listen address: `http://0.0.0.0:8080`

| Method | Path | Description |
|---|---|---|
| `POST` | `/a2a/register` | Register an AgentCard |
| `GET` | `/a2a/directory` | List all registered agents |
| `GET` | `/a2a/lookup?name=<n>` | Look up agents by name |
| `DELETE` | `/a2a/unregister?agent_id=<id>` | Remove an AgentCard |
| `GET` | `/health` | Health check (`{"status":"ok"}`) |

All endpoints return `application/json`. Errors use `{"error": "<message>"}`.

---

## 9. Key Rotation & Revocation

### Rotation Flow

```
1. Generate new Ed25519 keypair
2. Add old public key to RevocationList with timestamp
3. Persist new keypair to keystore
4. Persist RevocationList to ~/.local/share/yoami/revoked.json
5. Broadcast new PeerId to known peers (manual re-approval required)
```

### RevocationList JSON Schema

```json
{
  "revoked": [
    {
      "public_key_hex": "<64-char lowercase hex>",
      "revoked_at": 1713400000,
      "reason": "scheduled rotation"
    }
  ]
}
```

The `index` field (in-memory `HashSet`) is not serialized (`#[serde(skip)]`).

---

## 10. URI Scheme (Provisional)

Yoami uses the `agent://` URI scheme for addressing agents. IANA provisional registration is planned for Phase 4.

### Format

```
agent://<peer-id>/<capability>
```

Examples:
```
agent://12D3KooWAbc.../p2p_send
agent://12D3KooWXyz.../file_transfer
```

This scheme is currently **draft** and subject to change.

---

## 11. Versioning

Yoami follows [Semantic Versioning 2.0.0](https://semver.org/).

### Wire Format Compatibility

| Change | Version bump |
|---|---|
| New optional message field | Minor (backward-compatible) |
| New required message field | Major (breaking) |
| Removed message field | Major (breaking) |
| New API endpoint | Minor |
| Changed validation rule | Major |

Nodes running different minor versions of the same major version SHOULD interoperate. Nodes running different major versions are not guaranteed to be compatible.

---

## References

- [libp2p specs](https://github.com/libp2p/specs)
- [Noise Protocol Framework](https://noiseprotocol.org/)
- [JCS — JSON Canonicalization Scheme (RFC 8785)](https://www.rfc-editor.org/rfc/rfc8785)
- [Gossipsub v1.1](https://github.com/libp2p/specs/tree/master/pubsub/gossipsub)
- [Circuit Relay v2](https://github.com/libp2p/specs/tree/master/relay)
- [DCUtR](https://github.com/libp2p/specs/tree/master/relay/dcutr)
