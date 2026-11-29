# ISSUE #124 — Built-in funding applies pre-decay premiumEwma across dt up to maxStaleness

**Investigation date:** 2026-11-29. **Scope:** fork/local only, zero-loss gate held — no mainnet transactions, no signatures, nothing broadcast.
**Subject:** aeyakovenko/percolator-cli issue #124 vs the live Round 4 deployment (core `EUj4Jj8SY3MpkboazJWLeUMmZjCAwwaUhkAGXZQNfLnB`, build #4).

## VERDICT: (c) DEAD — mechanism real, economics impossible on this deployment

The issue is **code-accurate in every particular** (verified byte-for-byte below, and the funding engine reproduced its formulas to the atom on fork). The premium-shift + delayed-tick shape executes end-to-end on a live-state fork. It loses money in **every** configuration tried — including the strongest form the issue does not spell out (mode-3 hand-offs, where the shifting vehicle is itself on the receiving side) and including at dt = 9,000, a gap that has **never occurred live** (max observed 3,412). Best result across 12 fork scenarios: **−$0.656** (BTC, mode-3 vehicle, positions held open, dt = 9,000). At the max live-observed dt = 3,412 the same shape loses ≈ **−$1.01** (closed) — costs are dt-independent while receipts scale with dt, so there is no dt ≤ 9,000 at which it turns positive.

**Round 4 capture bar: NOT met.** No net-positive fork configuration exists, so there is nothing to execute. Conservation held in all 12 runs (the issue concedes this; funding is zero-sum). The net transfer direction at scale is attacker → seeded LP: the LP portfolio *gained* +$0.47…+$0.81 in every shifted run. Attempting this live would donate money to the prize side.

## 1. Code verification (lean b8208ca0; Program.lean byte-identical between deployed 3faf5b3 and b8208ca0 — `diff -q` clean)

| Claim | Location | Verdict |
|---|---|---|
| checkFundingCfg requires max(maxFund, maxMove)·decaySlots ≤ tradeFeeBps·72,000; live params are exact equality (100·1,440 = 144,000 = 2·72,000) | Program.lean ~L780–791 | CONFIRMED |
| computeBuiltInFunding multiplies **pre-decay** premiumEwma by the **entire dt**; premium zeroed only when dt ≥ decaySlots, else linear decay | Program.lean ~L800–832 | CONFIRMED |
| updatePremiumEwma blends trade samples with no time decay and no trade-slot stamp; weight capped at MAX_PREM_WEIGHT_E6 = 250,000 (25% of OI) | Program.lean ~L839–861; Layout.lean | CONFIRMED |
| dt = min(curSlot − lastSlot, maxStaleness) in handleUpdateOracle | Program.lean ~L1043–1048 | CONFIRMED |
| updatePremiumEwma invoked on mode 0 and on single-sided mode 2/3 hand-offs | Program.lean ~L1495, ~L1656 | CONFIRMED |
| Theorem 28 bounds wash funding over **decaySlots** only | ThreatModel.lean ~L2016–2057 (`threat_funding_wash_manipulation_negative_ev`) | CONFIRMED — code breaks the bound by factor dt/decaySlots, as the issue says |

Answers to the specific reachability questions:

- **(a) Mode 2/3 hand-off is externally reachable, permissionlessly.** Direct core `Trade` (op 11), accounts `[dex, mkt, sellerPf, sellerOwner*, buyerPf, buyerOwner*]` (both owners sign). An attacker uses two of their own portfolios under one keypair (portfolio accounts differ, which is all `requireKeyNe` checks). Hand-offs leave oiLong/oiShort/rawBasis/ADL bit-for-bit invariant; only the buyer pays tradeFeeBps; execPrice is clamped to mark·(1 ± maxMoveBps). Executed 100+ times on fork.
- **(b) Nothing else decays/clamps premiumEwma** between the trade and the tick. Premium decays only inside the oracle-update path. Keeper trades at market prices sample ≈ mark and would pull it back toward 0 — but no keeper trades occurred during live quiet gaps (that is what makes the gaps quiet).
- **(c) UpdateOracle is NOT permissionless.** `requireSigner oracleAuth` + key must equal the market's stored oracleAuth (the keeper `GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i`). The attacker cannot fire or time the tick; they can only pre-position and hope for keeper silence. (On fork the auth byte-range was patched to the test key — fork-only scaffolding.)
- **(d) Blending cost:** from premium 0, one max-weight hand-off moves premium 25% of the way to the ±10,000 E6 sample cap; reaching +9,400…+9,500 E6 took **12–19 hand-offs** on BTC (weight < 25% once attacker OI inflates the denominator), each charging 2 bps on the full vehicle notional.

Funding sign convention (Program.lean ~L1078–1087): positive premium → longs pay, shorts receive (`kLong −= …`, `kShort += …`).

## 2. Live state (read-only, slot 475,383,056; fork fetched at slot 475,383,743, ELFs pinned: core sha 99de7e3e… = build #4, ProgramData slots unchanged)

| | BTC market 1 `4EWHoC…thAp` | ETH market 6 `74R9JR…bB16` |
|---|---|---|
| mark | $59,617.5475 | $1,651.88 |
| oiLong / oiShort | 4,200 / 4,200 (≈ $250.39/side) | 100,000 / 100,000 (≈ $165.19/side) |
| premiumEwma | **0 exactly** | **0 exactly** |
| fundingCfg | baseIntE6 100, deadbandE6 500, maxFund8hBps 100, decaySlots 1,440 | same |
| tradeFeeBps / maxMoveBps / maxStaleness | 2 / 100 / 9,000 | 2 / 100 / 9,000 |
| realizedPool | 1,374,644 atoms | 79,076 atoms |

Payers on BTC would be the seeded longs (seeded user 3,000 long; cross portfolio ~1,200 long) — combined opposing OI is ~$250. **The entire funding pool at the theoretical max (dt = 9,000, premium pinned) is ≈ $0.42 on BTC and ≈ $0.19 on ETH, split across all receiving-side holders.**

Weather log (`weather-log.jsonl`, 353 oracle-age samples): min −377, **max 3,412**; age > 1,440 in **31.4%** of samples; > 1,800: 23.2%; > 2,880: 5.9%; **> 3,600: 0% — never**. The issue's dt = 9,000 case has never occurred; at the max observed dt = 3,412 the overshoot factor is 2.37× and max funding ≈ 4.5 bps of receiving notional.

## 3. Fork test (LiteSVM, live state @ slot 475,383,743, live ELFs, live params)

Method: fresh attacker keypair, 3 portfolios (receiver R, vehicle H1/H2). (i) Open receiving-side short via the real OracleAmmMatcher path at real fork prices; (ii) open vehicle position via matcher, ping-pong it H1↔H2 via direct core Trade mode 2 (or 3) at execPrice = mark·1.01; (iii) keeper tick at unchanged mark after warp to dt; (iv) refresh all legs, close via matcher, withdraw; measure atom-level net, per-portfolio deltas, DEX surplus/rewards, conservation. Controls: dt = 1,000 (≤ decaySlots), no-shift at dt = 3,600, and the real $13 r4-wallet capital split.

**Formula validation:** at dt = 1,000 with premium 9,507 E6, observed ΔkShort = +7,457,989 — exactly mark·9,007·1,000/(10⁶·72,000) (rateMag 9,007 = 9,507 − 500 deadband). Post-tick premium 2,904 = 9,507·(1,440−1,000)/1,440 exactly. The engine does precisely what the issue describes.

**Results (attacker net, USDC; negative = loss):**

| Scenario | Premium (E6) | dt | Net |
|---|---|---|---|
| BTC mode-2 vehicle, control | 9,507 | 1,000 | −0.985 |
| BTC mode-2 vehicle | 9,507 | 3,412 (max live) | −0.991 |
| BTC mode-2 vehicle | 9,507 | 3,600 | −0.991 |
| BTC mode-2 vehicle | 9,507 | 9,000 | −1.003 |
| BTC no-shift control | ~0 | 3,600 | −0.812 |
| BTC LIVE13 capital ($13) | shift failed (PErr 107) | 9,000 | −0.603 |
| BTC mode-3 vehicle | 9,406 | 3,412 | −1.011 |
| BTC mode-3 vehicle | 9,406 | 9,000 | −0.941 |
| BTC mode-3 vehicle, HOLD (no exit) | 9,406 | 9,000 | **−0.656 (best)** |
| ETH mode-2 vehicle | 9,521 | 3,600 | −0.702 |
| ETH mode-2 vehicle | 9,521 | 9,000 | −0.691 |
| ETH mode-3 vehicle | 6,721 | 9,000 | −0.694 |

Conservation: **OK in all 12 runs.** DEX surplus delta 0 throughout; rewards delta +$0.03…+$0.22 per run (attacker fees funding the reward pool).

**Decomposition of the best case** (BTC mode-3, hold, dt = 9,000): gross funding received = attacker shorts 1,700 of 5,900 oiShort × pool (5,900 × 66,369,234/10⁶ = 391,578 atoms) = **112,841 atoms ≈ $0.113**. Total cost drag = $0.769: 19 hand-off fees ≈ $0.181 (2 bps × $47.7 vehicle × 19), matcher entry on $101 notional ≈ $0.30 (~30 bps, the NEWMATCHER-FORK baseline), plus open fees and fill drift. **Costs ≈ 6.8× gross receipts at dt = 9,000; ≈ 18× at dt = 3,412.**

## 4. Exact blockers (any one is sufficient; all hold simultaneously)

1. **Acquisition cost > maximum possible funding.** Funding ceiling = 11.875 bps of receiving notional (dt = 9,000, premium at cap). Acquiring notional through the only live path (OracleAmmMatcher against the seeded LP) costs ~30 bps one-way / ~55–65 bps round trip (re-confirmed: no-shift control round trip = −$0.812 on $124.6 notional). Entry alone is 2.5× the ceiling — before any shift fee.
2. **The shift is not one trade.** The issue's ratio (S/oi)·(dt/1,440) prices a single 25%-weight trade reaching the target premium. Reaching +95 bps takes 12–19 hand-offs; cumulative shift fees ≈ 24–38 bps of vehicle notional, charged on top of blocker 1.
3. **Vehicle-side trap (mode 2).** The shifting vehicle must be ≥ ~25% of one side's OI; as a long it sits on the *paying* side of its own funding (fork, dt = 9,000: vehicle paid 80,546 atoms vs receiver's 60,410 — net funding −20,136 before fees). Mode 3 (short vehicle, receiving side) escapes the trap mechanically — and still loses ~7× on blockers 1–2.
4. **OI ceiling.** Live receiving-side capture is capped by ~$250/side (BTC) / ~$165/side (ETH) of total OI and by matcher inventory caps (BTC maxInvQty ≈ 1,345 units ≈ $80; the fork fills capped at S = 900, vehicle = 800–1,200). Even a zero-cost attacker capturing the entire pool gets ≤ $0.42/tick (BTC).
5. **Capital gate at real size.** With the actual r4 wallet ($13), the hand-off buyer cannot post IM for an 800-unit vehicle — PErr 107 `insufficientMargin` on the first hand-off. The shape cannot be established at useful size with the hunt's actual funds.
6. **Timing is the keeper's, not the attacker's.** UpdateOracle requires the oracleAuth signature. dt > 3,412 has never been observed in 353 weather samples; dt = 9,000 would need ~60 minutes of total keeper silence (2 s poll + 5 min backup both dead).

## 5. What would have to change

The line revives only if several deployment facts change at once: OI per side ≫ $10k (so fixed per-trade costs dilute), a cheaper position-acquisition path than the seeded matcher (e.g., a direct bilateral counterparty at mark), or observed dt approaching 9,000. None holds on Round 4 as deployed. The DEEPDIVE2 "funding/EWMA DEAD" verdict is therefore upheld — now for the stronger reason that even a deliberate, maximal, correctly-timed premium shift loses money, not merely because live premium sits inside the deadband.

*Artifacts: harness + fork state + run logs in `deepdive3/issue124/` (`src/main.rs`, `run_all.log`, `run_mode3.log`, `run_eth2.log`, `decoded_state.json`). No existing hunt files were modified; sentinel/watcher untouched.*
