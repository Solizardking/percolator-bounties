# REPIN #4 — Percolator Round 4 vs BUILD #4 (re-capitalized, ETH/USD expansion live)

**Date:** 2026-11-28 ~18:15–19:05 EST · **Method:** read-only mainnet reads + LiteSVM fork/sim only. No mainnet transactions. Sentinel process/state untouched.
**Question:** does the stale-mark + wind-down hunt survive build #4, and can the sentinel re-arm on the new pin against the re-capitalized deployment?

## VERDICT: GO-WITH-CHANGES

The hunt's **core mechanics are unchanged on build #4** — every handler on the stale-mark and wind-down sequences is byte-identical, and fork behavior matches build #3 exactly. **But the live fill path moved underneath the sentinel:** the LP portfolio was re-bound to the new OracleAmmMatcher program + a new ctx, so fills through the sentinel's current matcher path revert `invalidMatcher` (131). Re-arming the *pin/monitor* is safe now; re-arming the *trigger* requires the matcher re-point in the checklist below (items 1–2), which depends on the expansion recon's feed-account/ctx-params deliverable.

## 1. Fresh pin (read at slot 475,132,716; ELFs in `repin4/`)

| Program | ProgramData slot | sha256 | vs build #3 |
|---|---|---|---|
| core `EUj4Jj8…QNfLnB` | **475,128,896** | **99de7e3ec771253fc9d0a2b4344a669668424e1024239ee5cc3fa1e322ec6712** | **CHANGED (build #4)** |
| matcher (PropAMM) `GVN3LT…EwBBtp` | 475,000,389 | f959e3e3… | byte-identical |
| reward `CH9WNi…Zst9Utv` | 475,000,375 | 804335cb… | byte-identical |
| oracle_adapter `BTJX41…F9Tyoz` | 475,000,360 | 24f95b54… | byte-identical |
| **NEW matcher `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7`** | PD `A8QXu9…QmSpCyS`, deployed **475,130,783** | ELF 9dd76fac5441940f5a2c8c4d54347f70d938605848a74a91f681d8dd8fdcc0cd (45,520 B) | **NEW — now the LP's bound matcher** |

## 2. Hypothesis test: build #4 IS the expansion build — CONFIRMED

Build #4's source is aeyakovenko/percolator-lean commit **3faf5b3** ("#122 unlatched forceHaircut fix" + "100% buy-and-burn funding config"). Evidence chain:

- The 55c167f (build #3) → 3faf5b3 `Program.lean` diff contains **exactly two functional changes**; the ELF diff contains **exactly two changed functions** (82/84 normalized-identical, independently reproduced in `repin4/diff_fns.py`); they map 1:1 (below).
- **Market 6 (ETH/USD) could only have been created under build #4.** Market 6 (`74R9JRiAPgt1J7Aq9UVS2uhzY8hNds6J5tEjGwqAbB16`, mark $1,646.68) carries `rewardBps = 10,000` with a non-zero fundingCfg (100/500/100/1440). `fundingCfg` is immutable and validated only by `checkFundingCfg` at CreateMarket. Under build #3's version, rewardBps=10,000 ⇒ irrecovFeeBps=0 ⇒ `require (irrecovFeeBps > 0)` and `require (rewardBps < BPS_DEN)` both fail — uncreateable. Under build #4's version the budget is `tradeFeeBps × 72,000 = 144,000` and the live config saturates it exactly (maxFund 100 × decay 1440 = 144,000 ≤ 144,000). The fn@10137 change is precisely the expansion-enabling change.
- Deployment order on-chain agrees: core upgrade (475,128,896) → new matcher program deployed (475,130,783) → market 6 created / LP re-bound / re-capitalization.
- (Byte-exact build reproduction from source was not attempted; the identification rests on the 2↔2 function-level correspondence plus the createability proof above.)

## 3. The two changed core functions

**fn@828 = `realizeWinnerPnl`** (sole call site: `settleAndRefreshLeg`). The #122 fix:
- Escrow-branch entry: `deficitMode != 0` → `deficitMode != 0 || (forceHaircut && realizedPool < totalPosPnl)`.
- Full-pay branch: `(R ≥ T && T > 0) || forceHaircut` → `R ≥ T && T > 0`.
- **Net effect:** with `forceHaircut = false` the two builds are behaviorally identical in every state. The only divergence in the entire core: force-refreshing a *closed* winning leg while the pool is underfunded (R < T, deficitMode = 0) and other legs are still open — build #3 paid `floor(p·R/T)` immediately; build #4 holds the claim in escrow until all legs are flat, then pays the same pro-rata. Fill pricing, leg refresh, settle ordering, and all gates on both hunt sequences are untouched. On live market 1 today R (1,122,140) ≥ T (1,020,147), so the corner doesn't even bind.

**fn@10137 → fn@10157 = `handleCreateMarket` with inlined `checkFundingCfg`:** the rewardBps parameter and its `< BPS_DEN` require were dropped; the funding-config fee budget is now `tradeFeeBps × SLOTS_PER_8H` instead of the irrecoverable-fee slice. Admin-gated, creation-time only, no effect on any live handler for existing markets.

## 4. The fill path moved (the material change)

- LP portfolio `FZ2C2kHZAumbmW4fSTgPbFbYYsHEwGEoBNDzVSW5UUCQ` field `matcherCtx@112` now = **`FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36`** (1584-byte ctx owned by the NEW matcher `D9P5AejH…`, authority A3Mu2n, ctx seq 8), **not** the PropAMM ctx `6A7KGg4L…` (still on-chain, params unchanged: halfSpread 20 / impact 5 / maxFillQty 200 — but unbound and therefore unusable).
- Fork proof (live state, both ELFs): every `TradeWithMatcher` fill via (GVN3…, 6A7K…) reverts **131 `invalidMatcher`** — core requires the passed ctx to equal the LP's stored binding. This is state, not build: build #3's ELF fails identically on the new state.
- Fork probe via the new matcher: core's CPI widens to `[ctx, extraAcc, lpPfl]` when the ix carries a trailing extra account (n ≥ 7+k). With a dummy extra the CPI runs but the new matcher rejects with its own error **302** — the correct extra account (presumably its feed account) and the new ctx's quote params are the expansion recon's deliverable. I did not reverse the new matcher further (out of scope per brief).

## 5. Fork re-runs on build #4 ELFs + fresh state (slot 475,134,056, 50 accounts)

- **Targeted suite:** B0 baseline clean; T3 seq-wrap, T5 insurance deposit (par minting at the new NAV: insurance 84,138,000 == shares 84,138,000), T6 insurance round-trip (immediate withdraw reverts 118 bucket-lock; after +200 slots succeeds, net back to exactly baseline) — all identical to build #3. T7 StartEpoch still reverts (error flavor differs — state-driven; reward program is byte-identical and the pot is still below minBatchQuote). T15/T16 forged-authority battery: all rejected with build-#3 codes (102/111/122/101/105).
- **Refresh/settle differential (keeper-driven, faithful K advancement via patched-oracleAuth UpdateOracle pushes):** R3 normal path — loser settles **−593,319**, winner force=0 refresh realizes **+593,318** (1 atom rounding to the pool), R 1,122,138 → 1,715,457 on the loser settle. **Build #3 ELF on the same state produces identical numbers.** R2: force-refresh of an *open* leg reverts **119 `nonzeroState`** on **both** builds (forceHaircut only applies to closed legs — pre-existing gate, not a #4 change). R1: RefreshLeg on a leg-less portfolio reverts **125 `legNotFound`** (see checklist item 3); refresh of the real seeded prize-long leg succeeds.
- **T13 wind-down (build #4):** identical to build #3 — bilateral open ✓, StartWindDown at +9,001 slots ✓, ForceClosePair at +0 reverts **117**, at +11 succeeds ✓, prize-pair force-close ✓, caller net −4,748 (test-pair fees/funding only), conservation oracle clean.
- **T13V — wind-down prize at the new sizes:** force-closing the seeded market-1 pair at the fork mark moved **183,402 atoms out of prize-long equity (84,137,777 → 83,954,375) and 183,624 into prize-short equity (51,325,997 → 51,509,621)**; the third-party caller gained **exactly 0** from the pair (its −4,748 was its own test pair). **ForceClosePair pays leg owners only — re-confirmed at the new sizes.** The headline ~84.138 equities are mostly portfolio capital + the market-6 legs, which a market-1 force-close does not touch; our capture on this path still requires holding our own leg against the LP at the frozen mark.

## 6. Capture math at the new sizes (+60 / +100 / +200 bps) — BLOCKED on the new matcher

The Phase A stale-mark sequence cannot be re-run end-to-end until the new matcher's extra (feed) account is known (fork probe stops at matcher error 302). The old PropAMM numbers do **not** carry over — it is a different quoting engine. What is established:

- Core-side capture mechanics (mark/K/settle/realize/withdraw, maxFrontBps = 0, R ≥ T) are unchanged and fork-verified.
- LP depth is no longer a question for the sentinel's fixed clip: LP capital is **84,138,000** (~8× the ~10.4 of windows 1–4); the 8 × 200-raw clip's margin footprint (~$9.5 at the old sizes) is trivial against it. Fill *count* was never LP-capital-bound (impact is a ctx param); per-fill *capture* will be set by the new ctx's spread/impact equivalents — unknown layout, recon agent's scope.
- **Do not re-arm the trigger until a Phase-A-equivalent run through the new matcher clears in fork at +60/+100/+200.**

## 7. Fresh live state (read at slot 475,133,642)

**Conservation EXACT:** SPL vault 508,897,288 == C 339,223,645 + I 168,302,088 + R 1,122,140 + S 0 + Rew 249,415.
Market 1: ACTIVE, deficitMode 0, maxFrontBps 0, mark $59,397.38 (fork fetch $59,332.11), **exitWindow 10, maxStaleness 9,000 (re-confirmed on build #4)**, realizedPool 1,121,138, totalPosPnl 1,020,147, OI 3800/3800, rewardBps 10,000, rewardAccrued 179,587. Funding cfg 100 / 500 / 100 / 1440 (base +0.01%/8h, deadband ±0.05%, cap ±1%/8h); premiumEwmaE6 = +28 (inside deadband).
Prize surfaces (5 × 84.138 = $420.69 total): insurance 84,138,000 (shares 84,138,000); LP portfolio capital = equity **84,138,000**, flat; vault portfolio 84,138,000 flat; prize long equity 84,137,777 (capital 63,408,396 + m1 leg 3000 raw + m6 leg 100,000 raw, posPnl 179,411); prize short equity 51,325,997 (m1 leg posPnl 1,020,147 + m6 leg 100,000 raw). Market 6 (ETH/USD): insurance 84,138,000, OI 100,000/100,000, rewardAccrued 69,828.
**Attack side untouched:** portfolio `HDrUv5Fc…` 13,000,000 flat, 0 legs; wallet `2xmWCSAD…` 0.682003 USDC + 0.086832856 SOL. ✓

## 8. Re-arm checklist

1. **Re-point the sentinel's matcher:** program `GVN3LTDVGRstkxSYzg2Jw8YoguyvgHBTpewK8mEwBBtp` → **`D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7`**; ctx `6A7KGg4LgJhCr3qEGk6qNDPpEteTP3Svzovxa9pW6Te9` → **`FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36`**. Until then every fill attempt reverts 131 (atomic — no USDC at risk, but zero capture and a wasted SOL fee per attempt).
2. **Fill ix shape + quote params from the expansion recon:** the new matcher requires the trailing extra account in the TradeWithMatcher ix (core CPI `[ctx, extraAcc, lpPfl]` form) — identify the feed account it expects (dummy extra → matcher error 302) and read the new ctx's halfSpread/impact/maxFill equivalents; then clear a Phase-A-equivalent fork run at +60/+100/+200 bps before the trigger goes live.
3. **Conditional refresh (DEEPDIVE3 finding, re-confirmed on build #4):** RefreshLeg reverts **legNotFound (125)** on a leg-less portfolio — sentinel refresh bundles must include a RefreshLeg only for (portfolio, market) pairs where a leg actually exists; never bundle a blanket refresh.
4. **Pin update:** core ProgramData slot **475,128,896**, sha256 **99de7e3ec771253fc9d0a2b4344a669668424e1024239ee5cc3fa1e322ec6712**; add the new matcher program (ProgramData `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS`) to the sentinel's pin set — the fill path now depends on it, and an upgrade to it must trip the same PIN-HALT.
5. No change needed for: trigger threshold (+60 bps logic is core-side and untouched), wind-down tripwires (maxStaleness 9,000 / exitWindow 10 re-confirmed live), refresh force mode (keep force=0; the #122 escrow corner doesn't bind at live R ≥ T and doesn't affect force=0 at all).

*Artifacts: `repin4/` (ELFs, pin-summary.json, fork_state.tsv/json, fn dumps + diffs, fork4/ harness). Sentinel not touched; no mainnet transactions were made.*
