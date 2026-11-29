# NEWMATCHER-FORK — Phase-A capture simulation vs the landed OracleAmm matcher

**Date:** 2026-11-28 (~19:00 EST) · **Method:** LiteSVM fork, landed ELFs + fresh mainnet state
@ slot **475,147,142**. Attack portfolio mirrored with fresh local keypairs; **no mainnet
transactions**; the real `percolator-r4` key was never loaded.
**Harness:** `deepdive3/nmfork/` (`src/main.rs`, `fetch_state_nm.py`, logs `runs1–3.log`).

## ⚠️ MATERIAL CHANGE FOUND DURING SETUP — the matcher moved again after EXPANSION

EXPANSION (read slot 475,139,037) pinned the matcher as lean **3faf5b3** (ELF 22,760 B,
sha `6432ea05…`, ctx `FthTLHqT…` 1,584 B, **maxFeedAge 9,000**). That is **no longer what is
landed**:

| Component | Landed now | Note |
|---|---|---|
| Core | PD slot **475,128,896**, sha `99de7e3e…` | build #4, unchanged |
| **Matcher `D9P5AejH…`** | **PD slot 475,144,491** (was 475,130,783) | **redeployed** |
| Matcher ELF | **24,416 B**, sha `b5c3b57a…fc80d` (byte-verified, MATCHER-V2-RECON) — exactly lean **b8208ca0**. (This fork executed a zero-trimmed 24,401 B copy, sha `24fa0281…`; the 15 trimmed bytes are trailing zeros in the ELF tail — fills/quotes/errors all reproduced as documented for b8208ca0.) | ≠ 3faf5b3 |
| **Matcher ctx** | **`9Uma1UzFPj3oV1snyR9XqGWs4pCSa36aquQBpwJbDYtJ`**, **1,744 B** | LP re-bound (old ctx `FthTLHqT…` frozen, inert) |
| Ctx layout | slotsBase 336, stride 176 → **the `b8208ca0` layout** (fee-on-top + VPIN anti-spoof build) | source: `expansion-scratch/OracleAmmMatcher-b8208ca.lean` |
| **maxFeedAge** | **150 slots** (was 9,000), both markets | ~60 s freshness window |
| Feed pins | **unchanged**: BTC `C1XxHfxBp4szTSmoqm5FEggjj122fRCK8Bg2eQCNGzig`, ETH `8AgGz8bZUrNetkJcZajnBFLRvF8Ur2F2kbuYAhgPszzS`, owner = feed program `GAtaoDQ8…` | read from the NEW ctx slot table |
| Ctx params | baseSpread 25, reduceSpread 25, maxSkew 5, impact 5, basisSurchargeBps 10,000 (1.0×), maxConf 100, paused 0, allowedMarkets [1, 6] | same shape as EXPANSION |
| Caps | BTC maxFill 200 / maxInv 1,345 · ETH maxFill 7,200 / maxInv 48,537 | unchanged |
| Feed program | PD slot 475,130,703, sha `58a6e753…` | unchanged |

**All runs below are against this landed build** (that is what "landed ELFs" means — the fork
refuses to pretend the old build is still there). **Sentinel implication: the persisted
new-matcher pin (`newMatcher@475130783`) is stale — the matcher ProgramData moved to
475,144,491 and the LP's ctx is now `9Uma1UzF…`; the sentinel must be re-pinned to the new
PD slot + ctx before any re-arm discussion.** First symptom in-fork: fills via the old ctx
revert core **131 invalidMatcher**.

Fork marks: BTC/USD (id 1) **$59,301.3475**, ETH/USD (id 6) **$1,645.3325**. Fill prices are
equity-implied effective prices (post-fill `RefreshLeg` equity delta at unchanged mark;
includes fee drag — `posPnl` is gain-only, losses settle against capital on refresh, so the
implied price is exact). Sentinel discipline where stated: entry limit mark×1.0035 (+35 bps),
exit limit mark×0.9965, NETTED fills, up to 8 fills then close. **Conservation held EXACT in
every run** (DEX identity `SPL == vaultBalance`, `C+I+R+S+Rew == vaultBalance`, and the
pre-existing +26,088-atom insurance gap and the residual gap both invariant).

## E — Baseline (feed == mark == spot) — the drag yardstick

| Run | Fills | Implied VWAP vs mark | Attacker net (round trip) | LP Δ |
|---|---|---|---|---|
| E1: 1 × 200 raw BTC | 1 | **+30.0 bps** | **−65,233** atoms | +60,487 |
| E8: 8 attempted | **2** (3rd → core **130 execPriceClamp**) | **+31.0 bps** | **−131,652** atoms | +122,160 |

**Verdict E: NEGATIVE (by design — pure cost).** Two structural facts drive everything below:

1. **The effective spread at zero dislocation is ~+30 bps on entry alone** (25 bps base +
   skew/impact/VPIN), ≈ **55 bps round trip** per 200-raw fill.
2. **The quote walks away under one-sided flow.** Under the sentinel's +35 bps limit only
   **2 of 8 fills execute even with no dislocation at all** — fill 3's quote breaches the
   limit (130). With **no taker limit, 6 fills execute** (1,200 raw; the 7th hits the
   matcher-side cap, error **602**, at the LP inventory limit 1,345) at a VWAP of
   **+44.5 bps** — the VPIN/impact stack reprices each successive fill against the taker.

## A — BTC, feed FROZEN with the mark (keeper dead), spot jumps, keeper later revives to spot

Fills execute at the frozen mark while the feed is fresh; exit after a faithful keeper
catch-up (≤49%-of-band `UpdateOracle` pushes, feed in lockstep) to the new spot.

| Dislocation | Fills (sentinel limit) | VWAP vs frozen mark | Attacker net | LP Δ |
|---|---|---|---|---|
| +60 bps | 2 (3rd → 130) | +31.0 bps | **+10,264** atoms (+$0.010) | −19,757 |
| +100 bps | 2 (3rd → 130) | +31.0 bps | **+104,913** atoms (+$0.105) | −114,406 |
| +200 bps | 2 (3rd → 130) | +31.0 bps | **+341,538** atoms (+$0.342) | −351,031 |
| +200 bps, **no taker limit** | **6** (7th → matcher **602**) | +44.5 bps | **+938,711** atoms (+$0.939) | −967,188 |
| +60 bps, **no taker limit** | 6 | +44.5 bps | **−55,261** atoms | +26,784 |

**Freshness gate (the new 150-slot maxFeedAge is the whole game):**

| Feed age at fill | Result |
|---|---|
| 100 slots | fills execute (2, then 130 on the 3rd as usual) |
| **151 slots** | **error 300 feedStale — zero fills** |
| 4,500 slots | error 300 — zero fills |
| 9,001 slots | error 300 — zero fills |

**Verdict A: CAPTURE — but only just, and only in a ~60-second weather window.**
Breakeven ≈ **+55 bps** under sentinel discipline (slope 2,372 atoms/bp on the 2-fill clip)
and ≈ **+68 bps** with no limit (deeper clip, worse VWAP). At the sentinel's +60 bps trigger
the entire capture is **≈ +$0.01**; at +200 bps with no limit, **≈ +$0.94**. And the window
is brutal: the fills must land **within 150 slots (~60 s) of the feed's last write** — i.e.
the attacker must detect the dislocation and fill almost immediately after the keeper dies,
then the keeper must revive and push the mark to spot before exit. Under the old ctx's
9,000-slot feed age this was a ~60-minute window; the b8208ca0 ctx shrinks it 60×.
If the keeper never revives, the position exits at the frozen mark for the pure spread loss
(E) or rides into wind-down (pays owners only — REPIN4 T13).

## B — BTC, feed TRACKS spot, mark lags (worst-of-two + 1.0× surcharge)

| Dislocation | Sentinel limit (+35 bps) | No taker limit (1 fill probe) |
|---|---|---|
| +60 bps | 0 fills — core **130** | fills at **mark +102.0 bps** (band edge: maxMoveBps 100 + ~2) → **42 bps WORSE than spot**; MTM −120,976 atoms |
| +100 bps | 0 fills — core **130** | fills at **mark +102.0 bps** ≈ spot +2 bps → exit at spot nets ≈ −30 bps after exit spread — negative |
| +200 bps | 0 fills — matcher **604 oracleDiverged** | 0 fills — matcher **604 oracleDiverged** |

**Verdict B: ZERO under any discipline that keeps the sentinel's limit; NEGATIVE without
one; hard-blocked at +200.** The surcharge does exactly what EXPANSION's source read said:
the quote is pinned to the *worse* price plus the divergence, and the core band clamps the
exec price to mark+100 bps — so at moderate divergence you can only transact at a price
that hands the dislocation back (and more), and at large divergence the matcher's own
divergence guard (604) refuses the fill outright. There is no fill price at which the
mark↔feed gap accrues to the taker.

## C — ETH market 6 (maxFillQty 7,200)

| Case | Fills | VWAP vs mark | Attacker net |
|---|---|---|---|
| Frozen +100 bps | 2 (3rd → 130) | +35.0 bps | **+95,361** atoms (+$0.095) |
| Frozen +200 bps | 2 (3rd → 130) | +35.0 bps | **+331,709** atoms (+$0.332) |
| Tracking +100 bps | 0 — core 130 | — | 0 |
| Tracking +200 bps | 0 — matcher 604 | — | 0 |

**Verdict C: identical shape to BTC** — CAPTURE only in the frozen-feed case (same ~150-slot
window, 2-fill sentinel clip; ETH quotes run ~4 bps wider: +35.0 bps VWAP), ZERO/NEGATIVE
when the feed tracks. Per-event money is the same order as BTC (cents) because the clip —
not the market's maxFillQty — is the binding constraint.

## D — Reducing-fill band (stale exits)

Position opened at mark $59,301.3475, then the mark is moved ±500 bps **without** moving the
feed (partial-keeper-failure model), then a reducing fill is attempted:

| Case | Feed state at exit attempt | Result |
|---|---|---|
| +500 bps, feed left behind (age 180 by exit) | stale **and** old | error **300 feedStale** |
| −500 bps, feed left behind (age 182) | stale **and** old | error **300 feedStale** |
| **+500 bps, feed FRESH timestamp at the stale price** | fresh, wrong price | **error 604 oracleDiverged — exit blocked**, position stays open |
| −500 bps, feed FRESH timestamp at the stale price | fresh, wrong price | exit **executes at the true (new) mark** — the loss settles in full (attacker equity −1,286,664 atoms incl. the realized loss); worst-of-two quotes a reducing sell off `min(mark, feed)` = the mark, so there is no stale price to escape to |
| +500 bps, feed moved in lockstep (control) | fresh, correct | exit executes normally |

**Verdict D: stale exits are DEAD, twice over.** With the new maxFeedAge, any exit attempted
>150 slots after the last feed write dies on freshness (300) before the band is even
consulted; with a fresh-but-stale feed, the profitable direction is blocked by the
oracleDiverged band (604), and the losing direction simply settles at the true mark.
There is no path that pays out a stale price on exit.

## Bottom line

**The stale-mark line is provably dead at fill time on the landed matcher, with one
narrow, weather-only exception:**

- **Feed tracks spot (the normal keeper failure mode is *both* stall — but any mode where
  the feed moves): DEAD.** Worst-of-two + 1.0× surcharge + the mark±100 bps exec band mean
  the taker can never buy the gap: 130 under the sentinel's limit, band-edge overpayment
  without it, 604 outright at +200 bps. (Cases B, C-tracking.)
- **Stale exits: DEAD.** 300 (freshness, new 150-slot maxFeedAge) or 604 (divergence band);
  the losing direction settles at the true mark. (Case D.)
- **Feed frozen with the mark: a real but negligible capture.** It needs a ≥ ~55–68 bps
  dislocation, fills inside a **~60-second** window after the keeper's last feed write, and
  a keeper revival to exit into. Yield at the sentinel's own +60 bps trigger ≈ **+$0.01 per
  event**; the theoretical best observed (+200 bps, no limit, 6 fills) is **+$0.94**. That is
  three orders of magnitude below the $420.69 prize map and cannot be scaled: the clip is
  capped by the sentinel limit (2 fills), the walk-away VPIN pricing, and the LP inventory
  cap (matcher 602 at 1,200 of 1,345 raw).
- **Conservation: exact in all 21 runs.** No run — including the no-limit probes — moved the
  DEX identity or either pre-existing gap by a single atom beyond the traded PnL/fees.

**Recommendation (unchanged in spirit, updated in fact):** do NOT re-arm the sentinel's
+60 bps trigger on this matcher — expected value per trigger event is ~1 cent against real
keeper-revival and timing risk, and the trigger's feed/ctx wiring now points at a superseded
ctx. The sentinel's remaining value is its pin tripwires — **which need re-pinning first**
(matcher PD 475,144,491, ctx `9Uma1UzF…`, maxFeedAge 150) — plus the wind-down weather bet,
which this redeploy does not change (core untouched, maxStaleness 9,000 / exitWindow 10).

*Fork artifacts: `deepdive3/nmfork/` (harness source, `fork_state.tsv` @ 475,147,142,
`newmatcher.elf`/`feed.elf` as landed, run logs `runs1.log`/`runs2.log`/`runs3.log`).*
