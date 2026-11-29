# REPIN #5 — Percolator Round 4 vs BUILD #5 core (911a5fbb) + b8cca72f matcher

**Date:** 2026-11-29 ~11:20 EST · **Method:** read-only mainnet reads only (dev's Helius helper). No transactions, nothing signed. Sentinel re-baselined in place (pin constants only; trigger math and fill path untouched, trigger still DISABLED).
**Question:** what is actually deployed after this morning's two in-place upgrades (core build #5, then the Hawkes matcher), and can the sentinel re-baseline on the new pin?

## VERDICT: RE-PINNED — both upgrades verified byte-for-byte against their recorded build hashes

## 1. Fresh pin (read at slots 475,423,124–475,424,033; ELFs in `repin5/`)

Hashes are sha256 over the ELF's own extent (ELF phdr/shdr end — the sentinel's `programDataElfSha256` convention; a trailing-zero trim is WRONG here, every ELF legitimately ends in 15 zero bytes that are part of the file, and hashing the padded account buffer is also wrong — see EXPANSION §2).

| Program | ProgramData | Slot | ELF (extent) | sha256 (extent) | Verdict |
|---|---|---|---|---|---|
| core `EUj4Jj8…QNfLnB` | `4CY94Z1n…uhKkae6` | **475,402,199** | 91,920 B | **89e2f6ef96375b6c477e8658dcad230a8e204c173563c1c074114555be2480a5** | **CHANGED (build #5)** — prefix == recorded build hash `89e2f6ef` for lean 911a5fbb ✓ |
| matcher (PropAMM) `GVN3LT…EwBBtp` | `7c4avxCM…9GFkMaP` | 475,000,389 | 6,280 B | f84e1e42e6f31d62e4dadca922c25e0fe51471b52b7cec478f16786ecd88d796 | slot unchanged; padded-buffer hash f959e3e3… == REPIN4 baseline (byte-identical) |
| **NEW matcher `D9P5AejH…ZAgo7`** | `A8QXu9i8…QmSpCyS` | **475,418,910** | 24,392 B | **79726732fc255636fb5f525a13cb02589f88d25e3f7cdb4749f9935b6bf3d81f** | **CHANGED (b8cca72f)** — prefix == toly's recorded tested-build hash `79726732` ✓ |
| reward `CH9WNi…Zst9Utv` | `HvGz1viS…tn1SAoW` | 475,000,375 | 20,728 B | 2d91c613f5f8642a63680100f374e79eeafd76c1c77d1605da3f2e3436b2fd5d | slot unchanged; padded-buffer hash 804335cb… == baseline (byte-identical) |
| oracle_adapter `BTJX41…F9Tyoz` | `BqLjgyug…7EcKG35` | 475,000,360 | 20,360 B | 9968940f63c2c3552750b1115cb2c264a2f0bf282bbba75bde113e5b4c65fe14 | slot unchanged; padded-buffer hash 24f95b54… == baseline (byte-identical) |
| feed `GAtaoDQ…TzR2zX` (not sentinel-pinned; recorded) | `Ev645RH8…VcbbA3dxZ` | 475,130,703 | 19,824 B (unpadded) | 58a6e7533a1923aedcfdea09bc73efce457f1dbbbb455a4b245db2b0758d90c2 | unchanged since the expansion deploy |

**New pin string:** `core@475402199:89e2f6ef,matcher@475000389,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`

Both of today's claims check out on bytes, not trust:
- Core build #5 = lean **911a5fbb** (Issue #124 funding premium capped to min(dt, decaySlots)): the on-chain ELF hashes to exactly the recorded `89e2f6ef…`. (No local Lean→BPF build reproduction attempted — same as every prior repin; the recorded-hash match is the verification.)
- Matcher = lean **b8cca72f** (Hawkes time-decay vol): the on-chain ELF hashes to exactly the `79726732…` "tested build" hash from toly's cli commit be4e95c. His "live bytes == tested build" claim is TRUE.

## 2. Memory reconciliation (for the parent agent — MEMORY.md not edited here)

The externally-edited Round 4 vector-map claim *"deployed matcher is lean 3faf5b3, fee-on-top/VPIN not live"* is **wrong**:

- The deployed matcher NOW is lean **b8cca72f** (sha `79726732…`, PD slot 475,418,910) — verified above.
- Immediately before today's upgrade it was **b8208ca0** (sha `b5c3b57a…`, byte-verified 2026-11-28, MATCHER-V2-RECON) — the build in which fee-on-top/VPIN went live.
- **3faf5b3** was the earlier build at PD slot 475,130,783 (matcher ELF `6432ea05…`, 22,760 B), superseded on 2026-11-28. The memory bullet is two matcher builds stale.

## 3. Sentinel re-baseline (done, verified)

- Edited ONLY the pin block in `repo/scripts/_hunt-r4-sentinel.ts`: header pin comment, `PIN_LABEL`, core PIN slot (475,128,896 → 475,402,199), newMatcher PIN slot (475,144,491 → 475,418,910) + sha256 (b5c3b57a… → 79726732…), and the startup log tag (build #5 / REPIN5). Trigger math, gates, fill path, `MATCHER_EXTRA_ACCOUNT = null` — all untouched.
- `SENTINEL_SELFTEST=1` — ALL-PASS (15 cases) on the edited file.
- Restarted via sentinel-stop.sh / sentinel-start.sh. New START line carries the REPIN5 pin; state confirms: mode **monitor-until-feed-params**, **triggerDisabled: true**, halt: null, heartbeat fresh, **lastTick pinsOk: true — core:ok, matcher:ok, reward:ok, adapter:ok, newMatcher:ok**; `sentinel-watchdog.sh` prints **OK**. fills 0 / closes 0 / sigs 0 — nothing was sent.
- Untouched observation (fill-path, not pin): the sentinel's `MATCHER_CTX` constant still names the frozen ctx `FthTLHqT…` while toly's be4e95c says the live ctx is `9Uma1UzF…` (kept across the b8cca72f upgrade). Irrelevant while the trigger is disabled and the extra/feed account is unset (fills fail closed), but it must be reconciled in the same pass that ever sets `MATCHER_EXTRA_ACCOUNT`.

## 4. Fresh live state (read at slot 475,423,375)

**Conservation EXACT:** SPL vault 500,598,244 == DEX vaultBalance 500,598,244 == C 329,192,864 + I 168,302,088 + R 2,749,012 + S 0 + Rew 354,280.
Market 1: ACTIVE, deficitMode 0, maxFrontBps 0, mark $59,887.6475, oracle age 1,034 slots, **exitWindow 10 / maxStaleness 9,000 re-confirmed on build #5**, realizedPool 1,815,302, totalPosPnl 3,622,788, OI 3800/3800, rewardAccrued 240,184, fundingCfg 100/500/100/**1440** (decaySlots — the #124 cap input), premiumEwma 0.
**Attack side untouched:** portfolio `HDrUv5Fc…` capital **13,000,000, 0 legs, equity 13,000,000 ($13.00 flat)**; wallet `2xmWCSAD…` 0.682003 USDC + 0.086832856 SOL. ✓ Prize surfaces intact (m1 insurance 84,138,000 = shares 84,138,000; vault portfolio 84,138,000 flat; prize long equity 84,519,410; prize short 51,325,997).

*Artifacts: `repin5/` (dump_all5.py, read_state5.py, pin-summary.json, extent-trimmed ELFs for all six programs). No mainnet transactions were made.*
