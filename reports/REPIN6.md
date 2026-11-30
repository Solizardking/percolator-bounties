# REPIN #6 — Percolator Round 4 vs lean 9431d621 core (Issue #126 fix LIVE)

**Date:** 2026-11-29 ~15:50–16:00 EST · **Trigger:** weather watch PIN-CHANGE at 15:46 EST — core ProgramData slot moved 475,402,199 → 475,497,147. **Method:** read-only mainnet reads only (dev's Helius helper). No transactions, nothing signed. Sentinel re-baselined in place (pin constants only; trigger math and fill path untouched, trigger still DISABLED).
**Question:** what is the new core build, does it carry the #126 fix (9431d621), and can the sentinel re-baseline on the new pin?

## VERDICT: RE-PINNED — new core is lean 9431d621, byte-verified against toly's recorded live-bytes hash. **Issue #126 fix is LIVE on-chain; the #126 line is permanently dead.**

## 1. Fresh pin (read at slots 475,498,991–475,499,907; ELFs in `repin6/`)

Hashes are sha256 over the ELF's own extent (the sentinel's `programDataElfSha256` convention, same as REPIN5).

| Program | ProgramData | Slot | ELF (extent) | sha256 (extent) | Verdict |
|---|---|---|---|---|---|
| core `EUj4Jj8…QNfLnB` | `4CY94Z1n…uhKkae6` | **475,497,147** | 91,872 B | **61760d52a284e087998124817590895aa11686601a89cbbaea8024c28020f1b4** | **CHANGED** — identified as lean **9431d621** (see §2) |
| matcher (PropAMM) `GVN3LT…EwBBtp` | `7c4avxCM…9GFkMaP` | 475,000,389 | 6,280 B | f84e1e42e6f31d62e4dadca922c25e0fe51471b52b7cec478f16786ecd88d796 | unchanged — byte-identical to REPIN5 |
| NEW matcher `D9P5AejH…ZAgo7` | `A8QXu9i8…QmSpCyS` | 475,418,910 | 24,392 B | 79726732fc255636fb5f525a13cb02589f88d25e3f7cdb4749f9935b6bf3d81f | unchanged — byte-identical to REPIN5 (b8cca72f) |
| reward `CH9WNi…Zst9Utv` | `HvGz1viS…tn1SAoW` | 475,000,375 | 20,728 B | 2d91c613f5f8642a63680100f374e79eeafd76c1c77d1605da3f2e3436b2fd5d | unchanged — byte-identical to REPIN5 |
| oracle_adapter `BTJX41…F9Tyoz` | `BqLjgyug…7EcKG35` | 475,000,360 | 20,360 B | 9968940f63c2c3552750b1115cb2c264a2f0bf282bbba75bde113e5b4c65fe14 | unchanged — byte-identical to REPIN5 |
| feed `GAtaoDQ…TzR2zX` (not sentinel-pinned; recorded) | `Ev645RH8…VcbbA3dxZ` | 475,130,703 | 19,824 B | 58a6e7533a1923aedcfdea09bc73efce457f1dbbbb455a4b245db2b0758d90c2 | unchanged |

**Old pin:** `core@475402199:89e2f6ef,matcher@475000389,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`
**New pin:** `core@475497147:61760d52,matcher@475000389,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`

Only the core moved. Every other pin is byte-identical to REPIN5.

## 2. Build identification — the #126 verdict

**The new core ELF (91,872 B, sha256 extent `61760d52…`) is lean `9431d621` — the #126 fix. Evidence, in order of strength:**

1. **Recorded-hash match (the REPIN5 standard).** Toly's percolator-cli commit **a19548dae7fd1f61e17ab7c175ecd92d0a453b3b** (2026-11-29T20:44:45Z) is titled *"Mainnet round 4 upgraded in place to 9431d62 (fixes #126: IM check on mode 1/2/3 spread payers)"* and states in its body: **"Live bytes == 61760d52."** Our independently computed on-chain extent hash is `61760d52a284e087998124817590895aa11686601a89cbbaea8024c28020f1b4` — exact prefix match to the recorded live-bytes hash, computed from the chain, not from his claim.
2. **His devnet proof (same commit):** the mode 1/2/3 spread-out-below-IM trades that succeed on the old core **fail 107** on the new one; below-IM portfolios still exit (close at mark, counterparty-paid spread, full close, IM-restoring reduce, deposit+reduce, AMM max fills); liquidation / ForceClosePair / wind-down unaffected; full unwind 29/0; mainnet smoke AMM 44/0, conservation same-slot, prizes intact.
3. **Lineage (GitHub API, percolator-lean main):** HEAD is `9431d621` *"fix(tradeCore): enforce requirePortfolioIm on mode=1/2/3 spread payers (fixes percolator-cli#126)"* (2026-11-29T20:02:46Z), parent `b8cca72f` (matcher-only Hawkes commit), whose parent is `911a5fbb` (build #5). Exactly **one** core-changing commit exists after build #5, and it is the #126 fix.
4. **Timing/size consistency:** the fix committed 20:02:46Z; the on-chain deploy slot 475,497,147 landed ~20:46Z, two minutes before the a19548da commit recording it. ELF extent shrank 91,920 → 91,872 B (−48 B), consistent with a small tradeCore change; 32,062 bytes differ overall (relink/address cascade).

**#126 VERDICT: FIX LIVE.** The mode-1/2/3 spread-payer strip now hits `requirePortfolioIm` and fails 107 below IM. The ISSUE126.md watch line ("check at every repin — the reporter's fix landing kills it permanently") is **closed: killed**. The wind-down composition note in ISSUE126 §5 also dies with it — mode 1 still executes on a stale oracle, but it can no longer strip a portfolio below IM, so there is nothing left to compose. (No local Lean→BPF build reproduction attempted — same as every prior repin; the recorded-hash match is the verification.)

## 3. Sentinel re-baseline (done, verified)

- Edited ONLY the pin block in `repo/scripts/_hunt-r4-sentinel.ts`: header pin comment, `PIN_LABEL`, core PIN slot (475,402,199 → 475,497,147), and the startup log tag (lean 9431d621 / REPIN6). Trigger math, gates, fill path, `MATCHER_EXTRA_ACCOUNT = null` — all untouched.
- `SENTINEL_SELFTEST=1` — ALL-PASS (15 cases) on the edited file.
- Restarted via sentinel-stop.sh / sentinel-start.sh. New START line carries the REPIN6 pin; state confirms: mode **monitor-until-feed-params**, **triggerDisabled: true**, halt: null, heartbeat fresh, **lastTick pinsOk: true** (first monitor tick: mark $60,143.2575, dislocation +7.3 bps, deficitMode 0); `sentinel-watchdog.sh` prints **OK**. fills 0 / closes 0 / sigs 0 — nothing was sent.
- **MATCHER_CTX loose thread: unchanged by this build, left untouched as ordered.** The upgrade was core-only; the newMatcher ELF is byte-identical and toly's upgrade commits record no ctx rebind (his same-day AMM commit 84f037f explicitly ran UpdateOracleAmm on the existing ctx `9Uma1UzF…`, no rebind). The sentinel's `MATCHER_CTX` constant still names the frozen ctx `FthTLHqT…` vs live `9Uma1UzF…` — irrelevant while the trigger is disabled (fills fail closed), still owed before any trigger arming.

## 4. Fresh live state (read at slot 475,499,907)

**Conservation EXACT:** SPL vault 500,830,142 == DEX vaultBalance 500,830,142 == C 328,770,469 + I 168,302,088 + R 3,385,701 + S 0 + Rew 371,884.
Market 1: ACTIVE, deficitMode 0, maxFrontBps 0, mark $60,143.2575, oracle age 2,412 slots, **exitWindow 10 / maxStaleness 9,000 re-confirmed on 9431d621**, realizedPool 1,815,302, totalPosPnl 4,946,057, OI 3800/3800, rewardAccrued 249,808 ($0.2498 — still below the $1.00 minBatchQuote; the #125 epoch trigger is NOT met), fundingCfg packed 405324395992842340 (100/500/100/1440 — unchanged), premiumEwma 0.
**Attack side untouched:** portfolio `HDrUv5Fc…` capital **13,000,000, 0 legs, equity 13,000,000 ($13.00 flat)**; wallet `2xmWCSAD…` 0.682003 USDC + 0.086832856 SOL. ✓ Prize surfaces intact (m1 insurance 84,138,000 = totalInsShares 84,138,000; vault portfolio 84,138,000 flat; prize long equity 84,993,758; prize short equity 51,325,997).

**Posture after REPIN6:** unchanged watch — the surviving lines are the >60-min keeper-outage wind-down bet (needs us holding a leg; we hold none) and the reward-pot ≥ $1.00 StartEpoch threshold (#125). #126 joins #124 as closed-dead-by-upstream-fix.

*Artifacts: `repin6/` (dump_all6.py, read_state6.py, pin-summary.json, extent-trimmed ELFs for all six programs). No mainnet transactions were made.*
