# Round 4 — the scale-up: the book grows 10× (2026-11-30)

*Snapshot: 2026-11-30, on-chain reads at slots 475,890,875–475,891,624.
Read-only: no transactions, no signatures. Figures are the dated snapshot
they are — the sentinel is live and the numbers move.*

## What happened

On 2026-11-30 the operator scaled Round 4 up by an order of magnitude
(percolator-cli `7e71c80b → 5677c4d2`, five commits; the mainnet run in
`ed8fbc55`, run window 19:52:18–19:52:59 UTC, 50 ok / 0 failed):

- **All five prize targets topped up to exactly $841.38 USDC each** —
  prize set **$4,206.90** (was $422.99 at the 2026-11-29 snapshot).
- AMM caps raised in place (ctx `9Uma1UzF…`, spreads untouched):
  BTC maxInv 0.001345 → **0.0137**, maxFill 0.0002 → **0.002**;
  ETH maxInv 0.048537 → **0.492**, maxFill 0.0072 → **0.05**.
- The seeded user was closed against the old counterparty at the mark
  and **re-opened against the AMM vault**: LONG **+0.003 BTC**,
  SHORT **−0.1 ETH**. The old counterparty was withdrawn ($53.03) and
  its account closed. Prizes 4 and 5 now move with marks, funding and
  vault spread income.
- A fresh taker smoke ran on both markets at the new caps.

## Verified on-chain (not taken from the commits)

- **Conservation exact:** SPL vault == DEX vaultBalance ==
  **$4,235.479363** (C 2,550,922,147 + I 1,682,786,088 + R 1,186,162 +
  S 0 + Rew 584,966 atoms). The book grew **8.46×** vs REPIN6
  ($500.83). The $28.58 above the prize total is our $13.00 attack
  capital, $0.585 of accrued rewards, $1.186 residual and dust.
- **All five targets at exactly $841.38 equity** — both insurance pots
  (shares 1:1), the vault portfolio flat, the user cross
  (capital 821,182,213 + lockedMm 20,197,787) and the AMM LP
  (823,969,679 + 17,410,321). One nuance vs the manifest: the LP's BTC
  leg is −0.0022, not −0.0030 — it entered the reopen already long
  +0.0008, which the user's first fill reduced; market OI is balanced
  and both equities are exact.
- **Caps as stored match the commits exactly** (BTC 13700/2000,
  ETH 492000/50000, maxFeedAge 150, fee 2 bps).
- Counterparty account no longer exists. Attack side at this read:
  portfolio $13.00 flat, 0 legs — the all-in leg has since been
  opened (see A1 below).
- Program pins unchanged — the scale-up moved no code (see REPIN6 /
  REPIN7 for the current pin set; core is build #6, `9431d621`).

## The hunt at the new scale — line by line

**Wind-down weather bet (A1) — alive, mechanism unchanged, sizing is
now capital-bound.** The gate is the same: permissionless
`StartWindDown` once `curSlot − lastOracleSlot > maxStaleness`
(9,000 slots), `exitWindow` 10 slots, `ForceClosePair` settles at the
stale mark. What the bigger book changes is the surface, not our reach:
$4,235.48 now sits under the same stale-mark code, and in a wind-down
the Prize 4 ↔ Prize 5 pair (~$337 notional) settles at stale marks —
but that is the operator's money mispricing the operator's users; a
third party captures only through its own held leg, and we hold none.
Our $13.00 at 10% IM now affords exactly **one maxFill BTC leg
(~$115.9 notional, IM $11.59)** or one maxFill ETH leg (~$81.0) — not
both (IM $19.69). Capture at the +60 bps trigger dislocation ≈ $0.70
gross; ≈ $5.80 at 500 bps. The old fill-count-bound plan (~$93
notional) is obsolete; the binding constraint flipped to our own IM
capital. A full-headroom BTC leg (0.0115 BTC ≈ $666 notional) would
need ~$67 of IM. The all-in leg has since been **opened**
(2026-11-30, after the scale-up read above): the live quote stack
runs above the +35 bps playbook limit, so the open limit was widened
to mark +60 bps; the full mainnet-parameter simulation then cleared
cleanly, a $0.632003 top-up (tx
`2p3iJnpx4zmK36S4SLkS4x2ENCnPFRj6FqfKKhtiXwujuMEWuAAhrTmmKAXawKvBPZf8ieGRA3nKGaEsECKHMTfZ`)
brought capital to $13.632003, and the max-size leg filled —
**LONG 0.002 BTC @ $58,527.521955 = mark +41.8 bps** (fill tx
`57esGmXEF8XXiYCnUwQ7ACpsryjfbxAkpNmngTQPa96HyikFR4qYdqKgmtWY5YTm4qdG5ST2Ah7U9uzKNFFpF5jL`),
notional ≈ $117.06. Verified on-chain at slot 475,901,924:
IM $11.656764, MM $6.994059, capital $6.127219, portfolio equity
$13.121278 — entry drag $0.510725 (≈41.8 bps quote stack + 2 bps
fee), as priced in advance. The sentinel trigger remains
**disabled**.

**Reward-pot threshold (A2 / Issue #125) — WATCH, condition
unchanged.** The scale-up touched nothing in the reward path:
reserveRateE6 still 1,000,000, minBatchQuote still $1.00, and **no
reward epoch has ever run** (activeEpochId 0, totalQuoteSpent 0).
Accrual did pick up: pots now **BTC $0.3615 / ETH $0.2235**, on a
realized run-rate of ~$0.108/day (BTC) / ~$0.098/day (ETH) over the
last ~26 h — 3.7×/6.1× the old baseline, but that window includes the
scale run's own fills and smoke volume at 10× caps, so treat it as an
upper bound (organic floor ~$0.029 / ~$0.016 per day). At the run-rate
the $1.00 StartEpoch trigger is ~6 days out (BTC) / ~8 days (ETH);
at the floor, ~22 / ~49 days. The promotion condition — a pot crossing
~$12 with the rate still near 1,000,000, or epochs starting with no
keeper bids — is a function of the auction math, and every input to it
is byte-identical post-scale. Nothing about the bigger book
mechanically feeds the pot: the top-ups were deposit-only and fee-free.

**Pin / ctx stand-down watch (A3) — alive.** Upgrade authority still
not burned. The scale-up's cap raise ran through the existing ctx and
fired no tripwire (cap/deposit changes inside the ctx are not halt
conditions, by design). Any program move still halts first, questions
later.

**Predictor replay (cli `1de22cb9`) — inert.** The same scale commit
series changed the operator's own scale/smoke script: when a keeper
feed write lands mid-fill, their client replica now replays the quote
on the post-fill feed/mark at the landing slot to verify the executed
quote, instead of skipping the check — plus a caps-adoption
idempotency fix. No program, account or quote logic changed on-chain;
no replay/ordering/stale-write surface opens (the feed path is
untouched and the AMM still fails closed past 150 slots).

## Dead lines — unchanged, plus one

- **Issue #126 — permanently dead.** The mode 1/2/3 spread-payer IM
  strip was fixed upstream in core build #6 (`9431d621`, deployed at
  ProgramData slot 475,497,147; our independently computed ELF hash
  `61760d52…` matches toly's recorded live-bytes hash). Below-IM
  spread-outs now fail 107. Full record: [`REPIN6.md`](REPIN6.md).
- **Issue #124 — closed dead** (see [`ISSUE124.md`](ISSUE124.md);
  fixed in core build #5).
- Everything D1–D19 in [`../VECTOR-MAP.md`](../VECTOR-MAP.md) stands.

## Corrections this pass (bytes over claims — including ours)

- **Slots are not 400 ms here.** Chain-anchored blockTimes measure
  **≈4.66 slots/s**, so the 9,000-slot staleness gate is **≈32 minutes
  of wall clock, not the ~60 minutes** our earlier snapshots assumed.
  The exitWindow (10 slots) is ≈2.2 s; the AMM feed expiry (150 slots)
  is ≈32 s. The outage bar is still real — the worst crank gap
  observed today was ≈7.6 min, so the gate needs a silence ~4.2×
  that — but every time figure in the older record that was derived
  from 400 ms slots overstates by ~2×.
- **The sentinel watchdog cried wolf once.** Its post-restart health
  check fires at +20 s; a cold start takes ~55 s to first tick. The
  one "FAILED restart" on record (2026-11-30 18:57 UTC) was that
  window expiring before the first heartbeat existed — the sentinel
  was up, pins ok, and it ticked through the entire scale window
  without halting. Real monitoring gap ≈ 4 min 36 s. Cosmetic; noted
  so the log reads honestly.
- **Pin set re-baselined (REPIN7).** Upstream's cleanup closed the
  retired PropAMM matcher program on mainnet, so the legacy matcher
  pin was dropped from the sentinel tripwire — it read MOVED→null on
  every tick and masked the line. Current pin set:
  `core@475497147:61760d52,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`.
  Record: [`REPIN7.md`](REPIN7.md).

## Links

- Bounty site, Round 4: https://bounty.clawdcompute.us/round4
- The scale-up commits: percolator-cli
  [`ed8fbc55`](https://github.com/aeyakovenko/percolator-cli/commit/ed8fbc55)
  (mainnet run) ·
  [`5677c4d2`](https://github.com/aeyakovenko/percolator-cli/commit/5677c4d2)
  (master)
- Consolidated map: [`../VECTOR-MAP.md`](../VECTOR-MAP.md) ·
  re-pins: [`REPIN6.md`](REPIN6.md), [`REPIN7.md`](REPIN7.md)

*Method note: this record is research and monitoring. The sentinel is
monitor-only with its trigger disabled; nothing here documents arming
mechanics. The all-in leg is open at a +41.8 bps entry drag; capture
now depends on a stale-mark move, and none has occurred — the bounty
remains **UNCLAIMED**.*
