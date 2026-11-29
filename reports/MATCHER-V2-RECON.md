# Percolator Round 4 — OracleAmm Matcher UPGRADE Recon (b8208ca0)

Read-only recon, 2026-11-28 ~19:00 EST. Mainnet reads via the dev's Helius helper
(state sampled at slot 475,147,966); source: percolator-lean @ b8208ca0 and
percolator-cli @ 33a1a944 (fetched this run). No transactions sent; sentinel,
weather watcher, and hunt state untouched. Companion to EXPANSION.md (the
3faf5b3 matcher analysis) and REPIN4.md.

**Event:** at ~18:51 EST the weather watcher flagged PIN-CHANGE — the
OracleAmm matcher program `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` was
upgraded in place: ProgramData `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS`
moved slot **475,130,783 → 475,144,491**. The cli migration commit (33a1a944,
23:50:08Z) records the run: upgrade + new ctx + LP re-bind, vault dark ~9 s,
45/0 mainnet smoke, "LP +$0.116 net". Every claim below is verified on-chain.

---

## 1. BYTE VERDICT — the landed matcher is exactly lean b8208ca0

| Program | ProgramData | Deploy slot | Status |
|---|---|---|---|
| **oracle_amm_matcher `D9P5AejH…`** | `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS` | **475,144,491** | **UPGRADED** |
| core `EUj4Jj8S…` | `4CY94Z1nQZvTxuiHhTSXJyjPoF7uGMfWEcVkruhKkae6` | 475,128,896 | unmoved ✓ |
| old matcher (PropAMM) `GVN3LTDV…` | `7c4avxCM4WhL8HBsse9h1RrKghP6DVNqxxKAS9GFkMaP` | 475,000,389 | unmoved ✓ |
| reward module `CH9WNiji…` | `HvGz1viS3AJHz58frpFVeWKbe4MLUoygn7cEctn1SAoW` | 475,000,375 | unmoved ✓ |
| oracle adapter `BTJX41Ya…` | `BqLjgyugWit6noj6xx6d9bDkHwWQLpuKKrTx87EcKG35` | 475,000,360 | unmoved ✓ |
| feed program `GAtaoDQ8…` | `Ev645RH8k88mVrq8tkV1K7FFq44zFQ15jbsVcbbA3dxZ` | 475,130,703 | unmoved ✓ |

- ProgramData account is 45,565 B (45 B header + the same 45,520 B allocation).
  The ELF length taken from the ELF's own section headers is **24,416 B**
  (3faf5b3 was 22,760 B), and
  **sha256(ELF) = `b5c3b57a70890a511c06ac21286118ece6fc356efb20da0a38923413848fc80d`** —
  exactly the organizers' recorded build hash for the **lean b8208ca0** build
  ("sha b5c3b57a…", cli 33a1a944). **Verdict: the deployed matcher IS b8208ca0,
  byte-for-byte per the ELF-length hash convention** (the same convention that
  identified 3faf5b3 as 6432ea05…). Do NOT pin the padded hashes: full account
  = `2d0a64cd…`, 45,520 B ELF area = `c5b08f36…` — both include zero padding.
- The core is untouched, consistent with b8208ca0's "zero core changes".

## 2. CTX MIGRATION — brand-new ctx; LP re-bound; old ctx kept as tombstone

The 1,744 B layout could not be retrofitted into the 1,584 B account, so the
migration created a **new ctx** and re-bound the LP (manifest
`ammVault.previousCtx` / `ammMigration` in cli 33a1a944, confirmed on-chain):

| | Old ctx (previous) | **New ctx (live)** |
|---|---|---|
| Address | `FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36` | **`9Uma1UzFPj3oV1snyR9XqGWs4pCSa36aquQBpwJbDYtJ`** |
| Size / layout | 1,584 B, slotsBase 304, stride 160 | **1,744 B, slotsBase 336, stride 176** |
| maxFeedAge | 9,000 | **150** |
| Last quote slot | 475,131,107 (frozen) | 475,144,569 (smoke) |
| LP bound? | No (was, until re-bind) | **Yes** |

New ctx header (CONFIRMED on-chain): magic `MRET`, status 0, seq 8, owner
`A3Mu2nQdjJXhJkuUDBbF2BdvgDs5KodNE9XsetXNMrCK` (**still unburned** — params
remain owner-mutable, same CTX-OWNER-LIVE watch item as before), paused 0,
allowedMarkets [1, 6], **`percolatorProg` pinned = core `EUj4Jj8S…`**, and
spread params **identical** to the old ctx: base 25 / reduce 25 / maxSkew 5 /
impact 5 / confMult 10,000 / maxUtil 20,000 (200%) / crossBeta 5 / toxicMax 20 /
basisSurcharge 10,000 (1.0×) / quad 20 / volMult 10,000 / ewmaDecay 150.

Per-market slots (CONFIRMED): **feed key-pins unchanged** — BTC slot feed =
`C1XxHfxBp4szTSmoqm5FEggjj122fRCK8Bg2eQCNGzig`, ETH slot feed =
`8AgGz8bZUrNetkJcZajnBFLRvF8Ur2F2kbuYAhgPszzS`, feedOwner = the feed program
for both; corrGroup 1 both; maxInv/maxFill unchanged (BTC 1,345 / 200,
ETH 48,537 / 7,200); maxConfBps 100; **new: `tradeFeeBps` = 2 in both slots**
(read from the real Market accounts at Init); anti-spoof state live:
BTC `lastAmmInv` 100 / `lastAmmSide` 2, ETH 3,000 / 1 (the smoke's last
observed LP inventory), flowEwmaBiased BTC 1,065,784 / ETH 936,609 (smoke flow
registered — the authenticated-VPIN path is exercised and working).

**LP portfolio `FZ2C2kHZ…`: `matcherCtx` now = the new ctx** ✓, flat
(0 legs), capital 84,253,887 (see §5). The old ctx still exists, paused 0,
untouched since the migration — it is inert: no portfolio is bound to it and
core's TradeWithMatcher enforces the portfolio's bound ctx.

## 3. QUOTING MODEL DELTA — 3faf5b3 → b8208ca0 (landed ELF + b8208ca0 source)

The Lean diff for `OracleAmmMatcher.lean` is small and surgical. Per EXPANSION
conclusion:

| EXPANSION conclusion (3faf5b3) | Verdict on b8208ca0 |
|---|---|
| Worst-of-two pricing (buy ref = max(mark,feed)+confPad; sell = min−confPad), band-clamped to the mark | **STILL TRUE** — pricing branches byte-identical in structure; no diff hunks touch them |
| Basis surcharge = 1.0× \|mark−feed\| divergence charged to the taker | **STILL TRUE** — `basisSurchargeBps` 10,000 on-chain, code unchanged |
| 20 bps structural spread floor (validation: maxSkew + crossBeta ≤ base + reduce) | **STILL TRUE** — and now stated **net of fee**: fee-on-top (below) is added on top of the floor, validation unchanged |
| Fill caps BTC 200 / ETH 7,200; inventory + 200% util caps | **UNCHANGED** (confirmed in the live ctx) |
| Spread stack: base 25 / skew ≤5 / impact 5 / quad 20 / cross-beta ±5 / vol + toxic pads | **UNCHANGED** params and code, except the two items below |
| Core-side trade fee 2 bps, borne out of the LP's spread edge | **CHANGED — fee-on-top** (below) |
| VPIN/flow EWMA trusts the quote path's own fill accounting; permissionless Quote can nudge EWMAs | **CHANGED — authenticated VPIN** (below); the direct-quote flow nudge is now exactly zero |
| Feed freshness: age ≤ maxFeedAge (9,000), conf ≤ 100 bps, else no quote | **CHANGED — maxFeedAge 150** (below); enforcement code identical, parameter is per-slot immutable |
| Feed + mark written by the same keeper in the same tx | **CHANGED (keeper-side)** — feed now written on ≥3 bps moves + a pre-expiry heartbeat, decoupled from oracle pushes (cli README, 33a1a944); on-chain effect neutralized by worst-of-two + surcharge |
| Increasing fills gated on !paused && !ramping; reducing fills always-on inside the oracleDiverged band | **UNCHANGED** |
| Wind-down on markets 1/6 identical; ForceClosePair pays owners | **UNCHANGED** — core untouched by this upgrade |

**Fee-on-top (new).** Init now reads each market's `tradeFeeBps` directly from
its genuine core-owned Market account (owner == pinned `percolatorProg`,
magic, marketId all checked; ≤ 1,000 bps) and pins it in the slot (live: 2).
On **inventory-increasing fills only**, the quote edge becomes
`adjBase + skew + impact + quad + volPad + toxicPad + basisPad + tradeFeeBps`
— the taker's price worsens by exactly the market's trade fee, so the LP's
spread edge is no longer eroded by the 2 bps core open fee it pays.
**Who pays:** the taker, via price. **Where it accrues:** nowhere new — there
is no fee pot in the matcher; the core fee itself still routes inside core
exactly as before (insurance / `rewardAccrued` per market `rewardBps`).
Reducing fills get **no** fee-on-top (still reduceSpread 25 − skew rebate,
band-clamped). Theorem 7B was re-proved fee-aware: net flat-price round-trip
LP EV ≥ 0 unconditionally.

**Anti-spoof VPIN (new).** The slot gains `lastAmmInv` / `lastAmmSide`. The
flow EWMA no longer takes the quote's own claimed fill as input; at each quote
it computes the flow from the LP portfolio's **actual on-chain inventory
delta** since the last persisted observation
(`ammAuthFlowMag`/`ammAuthFlowIsBuy` over (prevSide, prevInv) → (curSide,
curInv) read from the Percolator-owned `lpPfl`). If inventory is unchanged —
which is always the case for a direct unauthenticated Quote call — the flow
delta is **identically 0** (Theorem 7E), and when additionally `dt == 0` the
quote skips EWMA writes entirely. The quote handler also now requires
`lpPfl.owner ==` the ctx's pinned `percolatorProg`, closing the fake-portfolio
variant. Flow magnitude per real fill is `fillQty × FLOW_ZERO / maxInv`,
persisted once (lastAmmInv is stored in the same write — no double-count).

**Fail-closed 150-slot feeds (new).** No new enforcement code — the change is
the new ctx's immutable per-slot `maxFeedAge` = **150 slots (~60 s)**, down
from 9,000. Past 150 slots without a feed write, every quote/fill reverts
`300 feedStale`. The restarted keepers write the feed on ≥3 bps moves plus a
heartbeat before expiry (FEED_MAX_AGE=150). At recon, both feeds were live
(publishSlot at the current slot, conf 0, authority = the keeper
`GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i`).

## 4. NEW SURFACE SCAN — nothing in the delta is a capture line

- **Fee-on-top accounting** — DEAD: pure price math inside the existing quote
  computation; no matcher-side accumulator exists to drain, core fee routing
  is untouched, and Thm 7B + the 45/0 mainnet smoke bound the rounding.
- **VPIN spoofing via direct Quote calls** — DEAD (this was the one live
  gripe against 3faf5b3 in EXPANSION §6): authenticated flow is identically
  zero without a real inventory change (Thm 7E), and `lpPfl` must be owned by
  the pinned core program.
- **VPIN manipulation via real wash flow** — DEAD as capture: moving the
  surcharge now requires genuine fills at ≥20 bps floor + fee-on-top each
  way; the surcharge only widens the hit side against the manipulator.
- **Vol-EWMA griefing via direct quotes** — DEAD (griefing-only, narrowed):
  later-slot direct quotes can still persist realized-vol updates, but vol is
  derived from actual feed moves, `volPad` is capped at toxicMax (20 bps),
  and it only widens spreads — future takers pay more, LP funds never move.
- **Feed-staleness edge cases at 150 slots** — DEAD: every edge fails closed
  (stale or future-dated publishSlot → error 300, no quote); feed/mark
  decoupling is charged to the taker by worst-of-two + the 1.0× surcharge; a
  dead keeper now darkens the AMM in ~60 s but the wind-down gate still needs
  the *core oracle* stale for 9,000 slots and pays owners only.
- **Old-ctx leftover (`FthTLHqT…`)** — DEAD: unbound and unreachable by any
  trade path (core enforces the LP's bound ctx = the new one); it can only
  absorb fundless direct quotes. Re-binding is owner-only.
- **`tradeFeeBps` pinning** — DEAD: read once at Init from the genuine
  core-owned Market account (owner/magic/marketId verified, ≤1,000 bps),
  immutable in the slot thereafter; live value 2 = the markets' real fee.
- **Migration/rebind window** — DEAD (historical): the ~9 s dark window was
  the owner's own upgrade+rebind sequence; not attacker-triggerable.

No fork run was warranted: the delta adds no new value-moving path — it
removes a state-spoofing surface, reprices an existing fee, and tightens a
freshness parameter. (Fork tooling remains available if the parent wants the
fee-on-top arithmetic re-run under LiteSVM regardless.)

## 5. PRIZE / CONSERVATION — exact; the +0.116 is the smoke's LP profit

Five targets, read at slot 475,147,966:

| Target | Baseline (EXPANSION) | **Now** |
|---|---|---|
| BTC insurance (market 1) | 84,138,000 | 84,138,000 |
| ETH insurance (market 6) | 84,138,000 | 84,138,000 |
| Vault portfolio `4oqFBi5V…` | 84,138,000 | 84,138,000 |
| User cross `9vtoSvrh…` | 84,137,777 | 84,137,777 (ETH-leg posPnl still +179,411) |
| **AMM LP `FZ2C2kHZ…`** | 84,138,000 | **84,253,887** |
| **Total** | **420,689,777** | **420,805,664** |

The total matches the weather watcher's 18:51 EST read (420.805664) **to the
atom**. The entire **+115,887** delta sits in the LP's `capital` — it is the
organizers' migration smoke profit (cli 33a1a944: "LP +$0.116 net" over the
45-check BTC+ETH round-trip smoke, takers = funder portfolios outside the
prize set). It is **realized trading PnL, not mark drift** (the LP is flat;
the gain is in capital) and **not an accounting change**: at DEX level,
`totalCapital` rose by exactly +115,887 (339,223,645 → 339,339,532) and
`totalRewards` by +8,700 of smoke-fill fee accrual (per-market
`rewardAccrued` now BTC 184,335 / ETH 73,780, summing exactly to DEX Rew).

**Conservation: EXACT.** DEX vault SPL = **509,021,875** == `vaultBalance` ==
C 339,339,532 + I 168,302,088 + R 1,122,140 + S 0 + Rew 258,115. The
structural +26,088 (DEX I vs Σ market insurance fields 168,276,000) is
unchanged. Counterparty `Afz1Uwae…` equity 51,325,997, unchanged. Our attack
portfolio was not read this run (not part of the recon scope) — no hunt txs
of any kind were sent.

## 6. NEW PINS + bottom line

**Pin updates for the sentinel / weather watcher:**
- oracle_amm_matcher `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` → PD
  `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS`, slot **475,144,491**,
  ELF 24,416 B, sha256
  **`b5c3b57a70890a511c06ac21286118ece6fc356efb20da0a38923413848fc80d`**.
- **Live ctx: `9Uma1UzFPj3oV1snyR9XqGWs4pCSa36aquQBpwJbDYtJ`** (1,744 B;
  parse with slotsBase 336 / stride 176; new fields `percolatorProg` @304,
  slot `tradeFeeBps` @+4, `lastAmmInv` @+160, `lastAmmSide` @+168).
  `FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36` demotes to previousCtx
  tombstone (still worth a liveness watch — it is paused 0 with a live owner).
- Feed-age alerts must rescale: the quote cutoff is now **150 slots**
  (halfway = 75), not 9,000. Feed accounts and feed-program pin unchanged
  (PD `Ev645RH8…` @ 475,130,703).
- Prize baseline resets to **420,805,664** (LP baseline 84,253,887).
- All other pins unchanged (table in §1).

**Does this upgrade re-open a capture line? No.** It strictly narrows the
surface: the one permissionless state-nudge EXPANSION found (direct-quote
VPIN/EWMA spoofing) is now provably zero, the core fee is charged to the
taker instead of silently eroding the LP edge, and feed freshness tightened
60× in the fail-closed direction. The stale-mark line stays **DEAD**
(worst-of-two + 1.0× basis surcharge untouched), and the wind-down remains a
weather bet on a 9,000-slot core-oracle keeper outage that pays leg owners
only. Standing watch items carry over: ctx owner still unburned
(CTX-OWNER-LIVE), reward pots still below the $1.00 StartEpoch line
(BTC accrued 0.184335 / ETH 0.073780 and creeping with flow), and any future
ProgramData move on any of the six pinned programs.
