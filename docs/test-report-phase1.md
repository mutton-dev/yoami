# Yoami Phase 1 テストレポート

**バージョン**: 0.1.0  
**フェーズ**: Phase 1 MVP LAN  
**実施日**: YYYY-MM-DD  
**実施者**:  
**環境**: macOS (PC-A) ⟷ macOS (PC-B) / 同一 LAN

---

## 1. 自動化統合テスト結果

`cargo test --workspace` による実行結果：

| テスト名 | 結果 | 備考 |
|---|---|---|
| `test_message_sign_and_verify_roundtrip` | ⬜ PASS / FAIL | 署名 → 検証のラウンドトリップ |
| `test_wrong_key_verification_fails` | ⬜ PASS / FAIL | 異なる鍵での検証失敗 |
| `test_replay_attack_rejected` | ⬜ PASS / FAIL | DaemonState による重複拒否 |
| `test_allowlist_deny_unknown_peer` | ⬜ PASS / FAIL | 未知ピア拒否 |
| `test_allowlist_allow_approved_peer` | ⬜ PASS / FAIL | 承認済みピアの許可 |
| `test_allowlist_blocked_peer_denied` | ⬜ PASS / FAIL | ブロック済みピアの拒否 |
| `test_stale_message_rejected` | ⬜ PASS / FAIL | 古いメッセージ（>5分）拒否 |
| `test_oversized_message_rejected` | ⬜ PASS / FAIL | 2 MiB メッセージ拒否 |
| `test_fingerprint_words_format` | ⬜ PASS / FAIL | 4語フィンガープリント形式 |
| `test_fingerprint_words_deterministic` | ⬜ PASS / FAIL | フィンガープリント決定性 |
| `test_ipc_request_json_format` | ⬜ PASS / FAIL | JSON-RPC 2.0 形式 |
| `test_multiple_unique_messages_all_accepted` | ⬜ PASS / FAIL | 複数ユニークメッセージの受理 |

**合計**: ___ / 12 PASS

---

## 2. 手動 E2E テスト結果（2台 macOS）

### 環境情報

| 項目 | PC-A | PC-B |
|---|---|---|
| ホスト名 | | |
| IP アドレス | | |
| macOS バージョン | | |
| peer_id | | |
| フィンガープリント（4語） | | |

### テスト手順チェックリスト

#### Step 1: 初期化
- [ ] PC-A: `p2p init` — キーペア生成成功
- [ ] PC-B: `p2p init` — キーペア生成成功

#### Step 2: Peer ID・フィンガープリント確認
- [ ] PC-A: `p2p id` — peer_id 表示
- [ ] PC-A: `p2p id --words` — 4語フィンガープリント表示
- [ ] PC-B: `p2p id` — peer_id 表示
- [ ] PC-B: `p2p id --words` — 4語フィンガープリント表示
- [ ] フィンガープリントを帯域外（電話・対面）で照合した

#### Step 3: Daemon 起動
- [ ] PC-A: `p2p-daemon &` — 起動ログ確認
- [ ] PC-B: `p2p-daemon &` — 起動ログ確認

#### Step 4: 相互ピア登録
- [ ] PC-A → PC-B: `p2p peer add bob <peer-id> --addr /ip4/x.x.x.x/tcp/5000 --accept-fingerprint <words>`
- [ ] PC-B → PC-A: `p2p peer add alice <peer-id> --addr /ip4/x.x.x.x/tcp/5000 --accept-fingerprint <words>`
- [ ] 誤ったフィンガープリントで拒否されることを確認

#### Step 5: メッセージ送受信（A→B）
- [ ] PC-A: `p2p send bob 'hello from Alice'`
- [ ] PC-B: `p2p recv` でメッセージ受信
- [ ] 受信時刻（目安 < 1 秒）: ___ms

#### Step 6: メッセージ送受信（B→A）
- [ ] PC-B: `p2p send alice 'hello from Bob'`
- [ ] PC-A: `p2p recv` でメッセージ受信
- [ ] 受信時刻（目安 < 1 秒）: ___ms

#### Step 7: Replay attack 拒否確認
- [ ] 同一 message_id を再送し、Daemon が `WARN replay rejected` を出力
- [ ] 受信側に重複配送されないことを確認

#### Step 8: 未知ピア拒否確認
- [ ] Allowlist に未登録の peer_id からの接続 → 拒否ログ確認
- [ ] Allowlist に未登録の peer_id へのメッセージ送信 → エラー確認

---

## 3. Acceptance Criteria 対応表（requirements.md §13）

| 受入条件 | 自動テスト | 手動テスト | 結果 |
|---|---|---|---|
| LAN 上で 1 秒以内に配送 | — | Step 5,6 | ⬜ |
| Ed25519 署名検証 | ✅ roundtrip | Step 5 | ⬜ |
| ±5分超の古いメッセージ拒否 | ✅ stale test | — | ⬜ |
| Replay（重複 message_id）拒否 | ✅ replay test | Step 7 | ⬜ |
| Allowlist 外ピア拒否 | ✅ allowlist test | Step 8 | ⬜ |
| フィンガープリント 4語形式 | ✅ fingerprint test | Step 2 | ⬜ |
| 1 MiB 超メッセージ拒否 | ✅ oversized test | — | ⬜ |

---

## 4. 不具合・観察事項

| # | 重大度 | 内容 | 対応状況 |
|---|---|---|---|
| 1 | | | |

---

## 5. 総合判定

- [ ] **PASS** — 全 Acceptance Criteria 満足、Phase 1 完了
- [ ] **CONDITIONAL PASS** — 軽微な問題あり、次フェーズ移行可
- [ ] **FAIL** — 重大な問題あり、修正後再テスト必要

**判定者コメント**:

---

*このレポートは `scripts/e2e_test.sh` を実行しながら記入してください。*
