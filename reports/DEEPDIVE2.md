# DEEPDIVE2 — Percolator Round 4: new attack-surface research on build #3

**Date:** 2026-11-28 (~17:05–17:25 EST). **Mode:** read-only + simulation only. No transactions, no signing, attack wallet untouched, execution harness (`exec*.ts` / `exec-state.json`) untouched.
**Baseline:** capture is measured net of 13.682003 USDC staged (13.00 portfolio + 0.682003 wallet).
**Method:** every handler verdict below is derived from the **landed build-#3 ELF** (`repin2/core.elf`, sha256 `14f326763cd17a85…`) via normalized cross-build function matching (`deepdive2/disasm.py`), cross-checked against the pinned source lines. Source claims — ours or the dev-supplied spec's — never override bytes.

---

## 0. Headline verdict

**No new VIABLE line exists on build #3.** Every prioritized surface was re-derived against the landed bytes and is either DEAD (proven closed) or BLOCKED by a precondition that is not attacker-schedulable (keeper silence ≳60 min, a bankrupt liquidation we cannot force, or a counterparty owner's signature). The one correction that matters for execution: **the wind-down / ForceClosePair line is NOT stale** — REPIN2 mislabeled which handlers changed in build #3 (see §1). It remains a contingent watch item, not a schedulable play. The stale-mark line remains the only positive-EV line, and the sim (§3) shows its +60 bps trigger is **not** the problem: exact breakeven is 43–45 bps, sub-43 bps entries lose money by construction, and the binding constraint is that BTC never dislocated ≥45 bps against the keeper mark in any window (max observed +9.0 bps).

**Deployed-build discrepancy — settled by bytes:** the landed core ELF is the organizers' **55c167f** build (ProgramData slot 475,099,932). The dev-supplied spec/plan's "deployed = 46969cd, 55c167f pending" describes the *previous* build (#2, slot 475,089,796) and predates the second upgrade. 46969cd is **not** what is live.

---

## 1. CORRECTION to REPIN2.md — which handlers actually changed in build #3

REPIN2 stated: "only handleStartWindDown (+27 insns) and handleForceClosePair (+11 insns, new ADL-health guard) changed; the ForceClosePair contingency line is STALE."

**That is wrong.** Normalized function-level matching between the build-#2 ELF (`repin/core.elf`) and the build-#3 ELF (`repin2/core.elf`) — immediates zeroed, so the comparison is relocation-proof — shows **exactly two functions differ in the entire program**, and by content (INSR magic checks 208/416/88, share burn, `insFronted` writes, SPL-transfer CPI, error paths 109/110/111/127) they are:

| Build #2 → #3 | Size | Identity (byte-derived) |
|---|---|---|
| fn @ insn 8143 | 315 → 342 insns | **handleWithdrawInsurance** |
| fn @ insn 8458 → 8485 | 386 → 397 insns | **handleDepositInsurance** |

REPIN2 assumed source layout order == ELF dispatch order; the two size deltas coincidentally matched its guess. The "ADL-health guard" it reported in ForceClosePair is in fact the **WithdrawInsurance gate** (`adlLong == adlShort == ADL_ONE`, else PErr.nonzeroOi 118). Consequences:

- **handleStartWindDown and handleForceClosePair are instruction-identical build #2 → build #3.** The wind-down line was never stale; the genesis + 8774e86 semantics in BYTE-READ Q3 hold verbatim on the live build.
- The build-#3 delta is *exactly* the 55c167f insurance change, matching `Program-55c167f-candidate.lean` instruction-for-instruction: DepositInsurance stamps `InsOff.lastDepositBucket = (slot >> 4) & 0xFFFFFFFF`; WithdrawInsurance's gate becomes: empty market → immediate; otherwise `insFronted == 0`, both ADLs == ADL_ONE (1,000,000,000), and ≥10 buckets (160 slots) since last deposit. The organizers' README (master d82bdc41, fetched 2026-11-28) independently states deployed mainnet core = 55c167f, upgrades 887ba02 → 46969cd → 6fe70e8.

### Insurance — CLOSED, now byte-proven (not just README-inferred)
The landed WithdrawInsurance retains signer + receipt-owner checks (error paths 111 ownerMismatch, 110 marketMismatch, 127 dexMismatch, 109 aliasedAccounts). The live receipt `9LzCRhTBJX4dWydKXE9qiXPzn6W6Hu81X1nckj2nvmeJ` (23,000,000 shares, `lastDepositBucket` = 0) is authority-owned, so the relaxed path is callable **only by the authority**. No non-authority call path exists → no loud flag; the $23 stays owner-removable, exactly as re-pin #2 concluded, now with byte evidence. Self-service angle also dead: payout = floor(shares × insurance / totalInsShares) with `insFronted` excluded from the base; live `insFronted` = 0 and `maxFrontBps` = 0, so a deposit→withdraw round trip returns ≈ the deposit. **Verdict: DEAD.**

### Pin re-verification (2026-11-28 ~17:20 EST, slot 475,117,872)
- Core: ProgramData `4CY94Z1nQZvTxuiHhTSXJyjPoF7uGMfWEcVkruhKkae6`, lastDeploySlot **475,099,932**, ELF sha256 `14f326763cd17a85…` — **MATCH. No build #4 landed during window 4.**
- Matcher / reward / adapter: lastDeploySlots **475,000,389 / 475,000,375 / 475,000,360** — **MATCH** (genesis slots; these programs have never changed across builds #1–#3, byte-verified at every pin).

---

## 2. Priority 1 — deficitMode reset via WindDown + ForceClosePair: **DEAD**

Re-derived from the 8774e86-line source (the deficit-relevant handlers are byte-identical in build #3 per §1) and checked at every write site.

**Lifecycle (verified):**
- **Set:** `writeOffShortfall` latches market byte 5 only for the *unfronted remainder* of a bankrupt shortfall, and only from Liquidate / ClearDeadLeg / ForceClosePair settle paths (`allowBankrupt = true`). Every other caller reverts on any bad debt. Live: byte 5 = 0, `insFronted` = 0, ADL = ADL_ONE both sides.
- **While set:** opens revert 115 (adlHaircutActive); `realizeWinnerPnl` escrows winner PnL while *any* `rawBasis > 0` market-wide; once all legs are flat it pays `floor(p × R / T)` per claim and decrements `totalPosPnl` by the **full** claim p. Hand-verified order-independent: Σpayouts ≤ realizedPool always; the last claimant collects the remainder including rounding dust. No underflow/overflow at live scale (p, R, T ≈ 1.5×10⁶; products ≈ 10¹² ≪ 2⁶⁴; all mul/div is checked or saturating by design).
- **Reset — all four sites require `totalPosPnl == 0`:**
  1. ForceClosePair (the one handler addition genesis → 8774e86 in the whole wind-down span): clears only if `rawBasisLong' == 0 && rawBasisShort' == 0 && totalPosPnl == 0`.
  2. ClearDeadLeg: identical triple condition.
  3. UpdateOracle empty-market fast-snap: clears only if `totalPosPnl == 0` (and the snap itself is oracleAuth-signed).
  4. `realizeWinnerPnl` itself: clears when its own payout drains `totalPosPnl` to 0.

**The spec's test path fails at both ends:**
- *Early reset:* impossible — escrowed winner claims (`totalPosPnl > 0`) keep deficitMode latched even after ForceClosePair zeroes both bases. There is no ordering of ForceClosePair / ClearDeadLeg / refresh that clears the flag while claims remain.
- *Pro-rata skim:* none exists — the escrow is exactly pro-rata and conservation-safe; being a winner under deficitMode only ever *reduces* what we could claim, never increases it. At `maxFrontBps = 0` the non-deficit path pays in full exactly when `realizedPool ≥ totalPosPnl`, where pro-rata == full anyway.
- *Trigger:* flipping deficitMode needs a leg to lose more than capital + lockedMm with shortfall > `insFronted` (= 0) — a ≳10% adverse keeper-pushed mark move against an open max-leverage leg. The mark is keeper-pushed and clamp-paced; we cannot schedule it, and engineering it with our own leg burns our own collateral for zero transfer to us.

**Verdict: DEAD** — no early reset, no pro-rata asymmetry, trigger not attacker-schedulable.

### Seeded-position extraction under wind-down/deficit (spec priority 4): **BLOCKED**
- ForceClosePair is signerless and settles pairs at the frozen K after `windDownSlot + exitWindow` (live exitWindow = 10) — but it pays **leg owners, never the caller**, and only settles value the legs already own at K. Capture requires *our* leg to be pre-positioned on the winning side before the freeze.
- StartWindDown is permissionless only when oracle age > maxStaleness = **9000 slots ≈ 60 min of keeper silence**. The keeper polls Coinbase+Kraken every 2 s with a 5-min cron backup; live oracle age at read time was 362 slots. Not attacker-controllable; the admin path is not us.
- Liquidate mode=1 (takeover) is solvent-liquidations-only, preserves oi/rawBasis/ADL bit-for-bit, and requires an under-MM victim. The seeded long (capital 10,823,658, lockedMm 10,665,337, posPnl +39,677) and short (capital 14,301,340, posPnl +1,475,178) are both healthy. Bilateral/tradeCore modes 1–3 need **both portfolio owners' signatures** — consenting zero-sum, cannot be forced on the seeded accounts or the LP.
- **Verdict: BLOCKED** by the keeper-silence precondition. Retained as a standing watch (see §7): if oracle age ever approaches 9000 while we hold a position, the sequence StartWindDown → wait exitWindow (10 slots) → ForceClosePair becomes live. That is a tail-event contingency, not a plan.

---

## 3. Priority 2 — oracle timing / PropAMM quoting: trigger is NOT the problem

**Quoting facts (byte/source-verified, unchanged in build #3):** the matcher quotes off the on-chain keeper mark, never live spot. `prepMatcherOffersLoop` flags `isRamping` for 150 slots after any ≥50%-of-band push and the PropAMM refuses quotes while ramping — **no fills at all during the pause, including closes**; the pause cannot be traded through, only waited out. Impact at live params: floor(200 × 5 / 1e6) = **0**, so effBps = halfSpread 20 bps exactly. Round-trip cost per fill ≈ 20 (entry spread) + 20 (exit spread) + 2 (entry fee, ceil) ≈ **42–45 bps** of the $11.846 notional (200 raw max fill).

**Sim S1** (`deepdive2/sim_breakeven.py`, Phase A integer fill model — the same model that reproduced the devnet-validated +$1.496 at +200 bps; it printed +$1.4936):

| Dislocation | Frozen mark, 8 fills | Fee both sides | Keeper-paced (+100 bps / 2 fills) |
|---|---|---|---|
| +10 bps | forced: **−$0.304** | — | no rational fill |
| +20 bps | forced: **−$0.209** | — | no rational fill |
| +30 bps | forced: **−$0.114** | — | no rational fill |
| +40 bps | −$0.020 | −$0.039 | −$0.005 (2 fills) |
| +44 bps | +$0.018 | −$0.001 | +$0.005 (2 fills) |
| +45 bps | +$0.028 | +$0.009 | +$0.007 (2 fills) |
| +50 bps | +$0.075 | +$0.056 | +$0.019 (2 fills) |
| +60 bps | +$0.169 | +$0.150 | +$0.042 (2 fills) |
| +100 bps | +$0.548 | +$0.529 | +$0.137 (2 fills) |
| +200 bps | +$1.494 | +$1.474 | +$0.509 (4 fills) |

**Exact frozen-mark breakeven: 43 bps** (entry-fee-only) / **45 bps** (fee both sides). Answers to the plan's specific suspicions:
- **+10–30 bps fills lose money by construction** (−$0.014 to −$0.038 per fill even with a frozen mark and a perfect exit). The +60 bps trigger is not "too high"; lowering it into the 10–30 band manufactures losses and violates zero-loss discipline. At most, +50 bps is defensible (+$0.019–0.075 per event).
- **Pause-window fills:** none exist — the PropAMM refuses quotes while `isRamping`; there is no clamped-to-spot quoting mode to exploit during the 150 slots.
- **Lagging-keeper pushes:** the only edge is the pre-push gap, already modeled above; dt==1 half-step pacing when OI > 0 halves each catch-up step, which *helps* the line marginally (more fills before convergence) but does not change the 43–45 bps floor.
- **Leg-refresh sequencing** (re-pin #1 resume changes): affects whether our fills settle cleanly, not the price — no extraction in sequencing; refreshLeg reprices cached margins at current K symmetrically.
- **Reduce-only close at stale mark** (organizers' INFO finding): real but exit-side only — tradeCore mode 1 / matcher closes skip `checkOracleFresh`, opens do not. It cannot create an entry; it only helps exit a position we already hold, which the normal line already does post-correction.

**Verdict: the line is VIABLE but EV-thin by design** (bounded extraction, per the organizers' own rehearsal), and its binding constraint is dislocation *frequency* — the keeper's 2 s poll / ≥10 bps push threshold held the mark within +9.0 bps of spot through three windows. No threshold change fixes that.

---

## 4. Priority 3 — funding engine / premium EWMA: **DEAD**

`handleUpdateOracle` is byte-identical build #2 → build #3 (§1: only the insurance pair changed). Prior sims (deepdive Sim 1b/1c/1d, re-run as part of S1's import) close it: premium samples clamp to ±1%, EWMA weight ≤25% per sample, funding per push is capped by the remaining oracle-clamp budget, and saturating the EWMA by wash trading costs ~200× the collectable funding (fills to saturate ≈72; cost $1.88 in spread+fees vs $0.0094 collected per push on a 1600-raw position). Funding settles long↔short through K — insurance is never a funding counterparty, and with `maxFrontBps = 0` there is no fronted-funding path either. Live `premiumEwma` = 0 (exactly neutral). DeficitMode interaction: escrow delays winner realization; it does not redirect funding to anyone. **Verdict: DEAD.**

---

## 5. Priority 5 — reward module: **DEAD** (doubly)

Live cfg `5CjsnHViXk6Nvj8hoGSW54W9YhggxzTggMsHitRxbAzx` read 2026-11-28: `minBatchQuote` = 1,000,000 atoms ($1.00), `reserveRateE6` = 1,000,000, `activeEpochId` = 0, `activeQuote` = 0, `rolloverQuote` = 0. Available pot = market `rewardAccrued` 170,091 ($0.170) + rollover 0 = **$0.17 < $1.00 minimum batch → StartEpoch reverts `belowMinBatch` today; no epoch can even start.** Even if it could: SettleEpoch computes `quotePaid = floor(qPot × totBids / (totBids + virtBids))` with virtual bids seeding the reserve, and the wSOL burn CPI executes **before** the state commit — a failed burn reverts the whole transaction, so "claim while burn fails" is impossible; ClaimQuote is receipt-bound to the original bidder. The pot is *sold at reserve*, not given away. Maximum theoretical capture is the $0.17 pot at ≈ its own price. **Verdict: DEAD.**

---

## 6. Priority 6 — residual cross-margin / fronting leak; C-1 class: **DEAD**

- Cross-margin: portfolios share `capital` across per-market legs, but `checkAllLegsFreshLoop` gates withdraw/trade on *every* leg's market being fresh in the same slot; deficitMode and fronting state are per-market; `realizeFrontedPnl` draws only the leg's own market insurance; opens in a deficitMode market revert 115. A throwaway market B is not available to us — InitMarket is marketAdmin-signed (authority). All relevant handlers byte-identical build #2 → #3. Structural isolation holds (matches the organizers' rehearsal BLOCKED result).
- Fronting: `maxFrontBps` = 0 on the live market (re-read today) → frontCap = 0; re-pin #1 already verified the realization path at 0. Unchanged in build #3.
- C-1 / init-field class: confirmed dead per spec and consistent with our records (CloseAccount zeroWordsLoop + MAGIC_CLOSED, DepositInsurance zero-on-init + MIN_FIRST_INS_DEPOSIT + dead-share NAV lock, `insFronted` blocks mints). Build #3's only init-adjacent change is the insurance deposit-bucket stamp, which *adds* a field write. No uninitialized-field branch found in the changed functions.

---

## 7. Live state snapshot (read-only, 2026-11-28 ~17:1x EST, slot 475,116,109)

Market `4EWHoCLweWAbb1DZ2sUfLRLnL9xvNJEwhnekaV7qthAp`: status ACTIVE, **deficitMode (byte 5) = 0**, `maxFrontBps` = 0, mark $59,231.4825, `lastOracleSlot` 475,115,747 (age 362 slots), `lastRampSlot` = 0, `windDownSlot` = 0, exitWindow 10, maxStaleness 9000, `realizedPool` 1,424,901, insurance 23,000,000, `insFronted` = 0, `totalPosPnl` 1,542,223, `totalInsShares` 23,000,000, OI 3800/3800, rawBasis 3800/3800, ADL = ADL_ONE both sides, activeLegs 4, `premiumEwma` = 0, `rewardAccrued` 170,091.
**Conservation exact:** DEX vault SPL 141,243,488 == C 116,622,406 + I 23,026,088 + R 1,424,903 + S 0 + Rew 170,091 (the 26,088 / 2-atom gaps vs market-side insurance/realizedPool are the known dust notes from re-pin #2).
Portfolios: ours `HDrUv5Fc91XjWn6AZPkwaYmFAducF5wPkxfUbkfHABAQ` 13,000,000 flat; vault portfolio 23,000,000 flat; prize long 3000 raw (posPnl +39,677), prize short 3000 raw (posPnl +1,475,178) — both healthy; **LP leg is now FLAT** (capital 10,485,808, unclaimed posPnl 27,368, equity 10,513,176) — the 800-raw third-party short present at re-pin #2 has closed; the remaining 800 of OI sits in another portfolio. PropAMM ctx: seq 34, halfSpreadBps 20, impactBps 5, maxFillQty 200, paused 0.

---

## 8. Ranked summary

| # | Line | Verdict | Blocker / evidence |
|---|---|---|---|
| 1 | DeficitMode early reset / pro-rata skim | **DEAD** | All 4 reset sites require totalPosPnl == 0; escrow exactly pro-rata, Σpay ≤ R; trigger not schedulable |
| 2 | Wind-down / ForceClosePair on seeded accounts | **BLOCKED** | Needs ≈60 min keeper silence (age > 9000); pays owners, not callers; handlers byte-identical in #3 (NOT stale — REPIN2 corrected) |
| 3 | Stale-mark / PropAMM (existing line) | **VIABLE, EV-thin** | Breakeven 43–45 bps; +10–30 bps fills are negative by construction; keeper held mark within +9 bps all windows |
| 4 | Funding / EWMA forcing | **DEAD** | Sim 1b–1d: caps + ~200× negative wash EV; byte-identical in #3; insurance never counterparty |
| 5 | Reward auction | **DEAD** | Pot $0.17 < $1.00 minBatch (can't start); pot sold at reserve via virtBids; burn-before-commit |
| 6 | Insurance withdrawal | **DEAD** | Byte-proven authority-only (owner checks in landed ELF); $23 owner-removable |
| 7 | Cross-margin / fronting / C-1 class | **DEAD** | Structural isolation; maxFrontBps = 0; init fixes verified |

## 9. Execution spec — best viable line (stale-mark, unchanged) + gates

No *new* line survived simulation, so per the dev's execution gate there is nothing new to fork-dry-run. The standing line's spec is unchanged from windows 1–4 with three adjustments from this research:

1. **Trigger:** keep +60 bps (optionally +50 bps; expected value per event $0.02–0.17 either way). Do **not** lower below +45 bps — sub-breakeven entries violate zero-loss discipline.
2. **Add an oracle-age tripwire alongside the dislocation trigger:** log `curSlot − lastOracleSlot` every poll; if age ever exceeds ~8,000 slots *while we hold a position*, arm the wind-down contingency (§2): at age > 9,000 → StartWindDown (permissionless) → wait 10 slots (exitWindow) → ForceClosePair our pair at frozen K. Precondition is a tail event; do not carry a position *hoping* for it.
3. **Gates before any future window (per the Cypherpunk plan):** (a) pin re-verified ≤5 min before start (all four ProgramData slots + core sha; cadence was ~40 min in round 4); (b) sim at exact live params (this report's S1 model) net-positive for the armed trigger; (c) **fork dry-run**: replay the exact fill/exit instruction sequence against a fork of current mainnet state (current slot, live oracle account, actual seeded market/LP/our-portfolio accounts) — pass criteria: fills execute at quoted effBps, exit settles, portfolio equity after exit ≥ equity before entry + expected net within rounding, conservation `V == C+I+R+S+Rew` holds on the fork post-exit, and no instruction depends on state the fork shows as changed since the pin. Staged funds stay staged until (a)+(b)+(c) all clear.

**Bottom line for the dev:** build #3 changed only the insurance door, and it is locked to the authority. The deficit/wind-down machinery the spec hoped to pry open is sealed at all four reset sites and byte-identical to the build we already pinned. The bounty, if it moves at all, moves on a ≥45 bps BTC dislocation or a keeper outage — both are weather, not engineering. The honest play is to keep the window armed and cheap, not to force fills below breakeven.

*Artifacts: `deepdive2/disasm.py` (cross-build function matcher), `deepdive2/sim_breakeven.py` (Sim S1), `deepdive2/read_state3.py` (live read), `deepdive2/winddown_b2.txt` / `winddown_b3.txt` / `fn8485_b2.txt` / `fn8485_b3.txt` (the two changed functions, both builds — filenames predate their identification as the insurance pair).*
