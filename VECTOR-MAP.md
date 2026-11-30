# Round 4 — consolidated vector map

*Snapshot: 2026-11-30 (sentinel live; figures move). Every verdict below is
derived from the landed on-chain ELFs and fork execution on live state —
never from source claims alone. "Bytes over claims."*

## Status

- **Bounty: UNCLAIMED.** No capture has occurred in Round 4. The only claim
  on this program family remains Round 1 (C-1 forged insurance shares,
  70 USDC, fixed upstream).
- **The book was scaled 10× on 2026-11-30** (percolator-cli `5677c4d2`;
  record: [`reports/R4-SCALEUP.md`](reports/R4-SCALEUP.md)). Prize set
  tracked (on-chain read, 2026-11-30, slot 475,890,875): **$4,206.90
  USDC** — five targets at exactly $841.38 each: BTC insurance 841.38 +
  ETH insurance 841.38 + vault portfolio equity 841.38 + LP equity
  841.38 + user-cross equity 841.38 (the user now sits **against the
  AMM vault**: +0.003 BTC / −0.1 ETH; the old counterparty was closed).
- Conservation: **exact** at every sample (2026-11-30, slot 475,890,875:
  SPL == DEX vaultBalance == $4,235.479363 == C 2,550,922,147 +
  I 1,682,786,088 + R 1,186,162 + S 0 + rewards 584,966 atoms).
- Attack side: portfolio `HDrUv5Fc91XjWn6AZPkwaYmFAducF5wPkxfUbkfHABAQ`
  now holds the all-in leg — **LONG 0.002 BTC @ $58,527.521955**
  (opened 2026-11-30 after a clean full-parameter simulation; fill tx
  `57esGmXEF8XXiYCnUwQ7ACpsryjfbxAkpNmngTQPa96HyikFR4qYdqKgmtWY5YTm4qdG5ST2Ah7U9uzKNFFpF5jL`),
  IM $11.656764, equity $13.121278 at slot 475,901,924 after $0.510725
  of entry drag; wallet `2xmWCSAD9bpUEysG9jTXkwWYLWRfGK57KdUngjSesaCs`
  0.05 USDC + 0.086815599 SOL. Capture baseline 13.682003 USDC.
  Four execution windows: zero fills, zero loss. The wind-down leg is
  open; capture depends on a stale-mark move.
- Sentinel: **monitor-only, trigger disabled.** Zero-loss gate: no
  signature until a full mainnet-parameter simulation of the exact
  observed pattern clears.

## ALIVE — monitor only

| # | Vector | Why it survives | Gate / state |
|---|---|---|---|
| A1 | Wind-down weather bet | Oracle staleness → permissionless `StartWindDown` → `exitWindow` → `ForceClosePair`; handlers byte-identical across builds #2→#5 | Needs `curSlot − lastOracleSlot > maxStaleness` (9,000 slots ≈ **32 min** of total keeper outage — measured 4.66 slots/s; corrects the ≈60 min figure in earlier snapshots) **and** holding a leg (we hold none). Identical on ETH market 6. Keeper intel: 2 s poll + 10 bps trigger + 5 min backup. At the scaled caps our $13 is IM-capital-bound: one maxFill BTC leg ≈ $115.9 notional (capture ≈ $0.70 at the +60 bps trigger); full headroom (0.0115 BTC) needs ~$67 IM |
| A2 | Reward-pot threshold | `StartEpoch` cannot open below the $1.00 min batch quote | Accrued BTC $0.3615 / ETH $0.2235 (2026-11-30 read) — below threshold; watched. Zero epochs have ever run; run-rate ~$0.108 / ~$0.098 per day (upper bound — includes scale-run volume) puts the $1.00 trigger ~6 d (BTC) / ~8 d (ETH) out. Promotion condition unchanged by the scale-up |
| A3 | Pin / ctx watch | The upgrade authority is **not burned**; any matcher ctx param change or pause flip is a stand-down event | **Fired 2026-11-29:** baseSpreadBps 25→13, reduceSpreadBps 25→13, crossBetaBps 5→3, maxSkewBps 5→3 |

## DEAD — with the one-line reason

| # | Vector | Reason |
|---|---|---|
| D1 | Stale-mark / PropAMM dislocation | OracleAmm prices fills worst-of-two (buys reference max(mark, feed), sells min), charges a surcharge equal to the full mark↔feed divergence, exits are band-pinned to the mark (error 604), and the keeper writes the feed in the same transaction as every oracle push. Breakeven was 43–45 bps; max dislocation observed in four windows +9.0 bps |
| D2 | Funding / Issue #124 (Theorem 28) | Mechanism real and code-accurate, economics impossible: best of 12 fork scenarios −$0.656 at dt 9,000 (never observed live; max 3,412 of 353 samples); funding ceiling 11.875 bps vs ~30 bps one-way matcher entry; whole funding pool ≈ $0.42 BTC / $0.19 ETH per tick; the $13 wallet can't even establish the position (`insufficientMargin`). Upstream fixed it in core build #5 |
| D3 | C-1 forged insurance shares (Round 1 path) | `CloseAccount` zeroes the buffer and stamps `DEAD`; every init path calls `zeroWords` first; `WithdrawInsurance` requires `curSh ≤ totalInsShares` |
| D4 | Insurance withdraw (non-authority) | Authority-gated (byte-proven on build #3); payout excludes `insFronted`; a deposit→withdraw round trip returns ≈ the deposit |
| D5 | DeficitMode reset / pro-rata skim | All four reset sites require `totalPosPnl == 0`; the escrow is exactly pro-rata and conservation-safe; the trigger (bankrupt shortfall) is not attacker-schedulable |
| D6 | Funding / EWMA gaming (general) | Premium sits inside the deadband live; deliberate maximal timed shift also loses (see D2) |
| D7 | Oracle adapter trust path | Adapter is deployed but unused by this deployment: zero adapter-owned accounts; market 1's `oracleAuth` is the plain keeper keypair |
| D8 | DEX / cross-program accounting | There is no separate DEX program (the DEX account is core-owned); conservation held under every fuzz oracle |
| D9 | PropAMM stored-quote arb | The quote reads `markP`/`maxMove` from the CPI payload the core writes in the same transaction; `applyExecSpread` rejects `|execPrice − mark| > maxMoveBps` |
| D10 | ELF-level fuzz (core, build #3) | 40,000 sequences / 206,757 txs on the landed ELFs over forked live state, conservation + capture oracles after every tx: **0 hits** |
| D11 | Matcher↔core composition fuzz | 80,000 sequences on core #4 + matcher `b8208ca0`: **0 conservation breaks**; Tracking max net = 0, Chaos max net = 0 |
| D12 | Reward quoteVault / burn auction | Epoch cannot start (pot < $1.00 gate) and an attacker funding the gap carries ~11:1 negative carry |
| D13 | Keeper / crank mark forcing | The mark has exactly one writer — the keeper keypair, via a signer-checked, clamped instruction |
| D14 | Feed program influence | Keeper-only writes; no third-party influence path (WAVE2) |
| D15 | Market 1 vs market 6 asymmetry | Parameters byte-identical; cross-market isolation verified on fork (WAVE2) |
| D16 | Insurance share-accounting fuzz (build #4) | 40,000 sequences clean (WAVE2) |
| D17 | Healthy liquidation of prize portfolios | Simulations return `positionHealthy` (0x74) / `legNotFound` (0x7d) |
| D18 | Cross-margin isolation drain | Fixed after Round 2 |
| D19 | Frozen-feed residual (matcher V2) | +$0.01 at the +60 bps trigger (fork max +$3.35 at −500 bps with repeated clips); needs feed+mark frozen ~60 s and keeper revival to exit; conservation exact throughout — not a claim path, trigger not re-armed |
| D20 | Issue #126 — mode 1/2/3 spread-payer IM strip | Fixed upstream in core build #6 (`9431d621`, ProgramData slot 475,497,147): below-IM spread-outs now hit `requirePortfolioIm` and fail 107. Byte-verified — our ELF extent hash `61760d52…` matches toly's recorded live-bytes hash. The wind-down composition note died with it (mode 1 still executes on a stale oracle, but can no longer strip a portfolio below IM). Permanently dead — [`reports/REPIN6.md`](reports/REPIN6.md) |

## Build pins (byte-verified)

Hashing convention: sha256 over the ELF's own extent (phdr/shdr end).

| Program | Build | ProgramData slot | ELF sha256 | Size |
|---|---|---|---|---|
| core `EUj4Jj8SY3MpkboazJWLeUMmZjCAwwaUhkAGXZQNfLnB` | #3 `55c167f` | 475,099,932 | `14f326763cd17a85…` | 160,000 B (padded) |
| core | #4 `3faf5b3` | 475,128,896 | `99de7e3ec771253f…` | 160,000 B (padded) |
| core | #5 `911a5fbb` | 475,402,199 | `89e2f6ef96375b6c…` | 91,920 B |
| core | **#6 `9431d621`** (#126 fix) | **475,497,147** | **`61760d52a284e087…`** | 91,872 B |
| matcher `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` | `3faf5b3` | 475,130,783 | `6432ea05…` | 22,760 B |
| matcher | `b8208ca0` (fee-on-top + VPIN) | 475,144,491 | `b5c3b57a…` | 24,416 B |
| matcher | **`b8cca72f`** (Hawkes time-decay vol) | **475,418,910** | **`79726732…`** | 24,392 B |
| PropAMM `GVN3LTDVGRstkxSYzg2Jw8YoguyvgHBTpewK8mEwBBtp` | genesis | 475,000,389 | byte-identical at every pin — **program closed on mainnet by upstream cleanup 2026-11-29; pin dropped (REPIN7)** | — |
| reward `CH9WNijiS9p6bKfSEgpHXujAJuxUJ29rgynZuZst9Utv` | genesis | 475,000,375 | byte-identical | — |
| adapter `BTJX41YamU8Y74FCcUGMGbjxwamrc2artBUvViF9Tyoz` | genesis | 475,000,360 | byte-identical | — |
| feed `GAtaoDQ8xE3JabMgcJj79PMwQTZLWfp9eZbJ1sTzR2zX` | — | 475,130,703 | `58a6e753…` | 19,824 B |

Current pin string (REPIN7 — legacy matcher pin dropped after upstream
closed that program):
`core@475497147:61760d52,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`

## Key addresses (public on-chain data)

| Role | Address |
|---|---|
| DEX | `6ogqEo6qbCY5dmjkBQNXntoESE4HDHwKQGnushbPysFn` |
| Market 1 (BTC/USD) | `4EWHoCLweWAbb1DZ2sUfLRLnL9xvNJEwhnekaV7qthAp` |
| Market 6 (ETH/USD) | `74R9JRiAPgt1J7Aq9UVS2uhzY8hNds6J5tEjGwqAbB16` |
| Live matcher ctx | `9Uma1UzFPj3oV1snyR9XqGWs4pCSa36aquQBpwJbDYtJ` |
| Feeds: BTC / ETH | `C1XxHfxBp4szTSmoqm5FEggjj122fRCK8Bg2eQCNGzig` / `8AgGz8bZUrNetkJcZajnBFLRvF8Ur2F2kbuYAhgPszzS` |
| Reward cfg | `5CjsnHViXk6Nvj8hoGSW54W9YhggxzTggMsHitRxbAzx` |
| Keeper | `GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i` |
| Upgrade authority (not burned) | `A3Mu2nQdjJXhJkuUDBbF2BdvgDs5KodNE9XsetXNMrCK` |
| LP portfolio | `FZ2C2kHZAumbmW4fSTgPbFbYYsHEwGEoBNDzVSW5UUCQ` |
| Seeded user portfolio | `9vtoSvrhv5vw7qt6oUdBw835B4pejrmbjGmie3uz2RMh` |
