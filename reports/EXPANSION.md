# Percolator Round 4 — ETH/USD Expansion Recon (2026-11-28, read-only)

Sources: percolator-cli commits 443c9ac8 / 93f9e16b / b1414854 / 44c6b89c / 14176d4a
(lean-mainnet-r4.json at 443c9ac8), percolator-lean @ b8208ca0, mainnet reads via the
dev's Helius helper. No transactions sent. (Written incrementally; sections marked
CONFIRMED are on-chain-verified, MANIFEST = repo claim awaiting chain read.)

## 1. Identities (MANIFEST, from lean-mainnet-r4.json @ 443c9ac8)

| Thing | Address |
|---|---|
| Core (unchanged program) | `EUj4Jj8SY3MpkboazJWLeUMmZjCAwwaUhkAGXZQNfLnB` |
| DEX (unchanged) | `6ogqEo6qbCY5dmjkBQNXntoESE4HDHwKQGnushbPysFn` |
| **oracle_amm_matcher (NEW)** | `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` (cli: build 3faf5b3, sha prefix `6432ea05…`) |
| **Feed program (NEW, "operator feeds")** | `GAtaoDQ8xE3JabMgcJj79PMwQTZLWfp9eZbJ1sTzR2zX` |
| **ETH/USD market, id 6 (NEW)** | `74R9JRiAPgt1J7Aq9UVS2uhzY8hNds6J5tEjGwqAbB16` |
| **OracleAmm ctx (NEW, covers BTC+ETH)** | `FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36` |
| AMM LP portfolio (existing, RE-BOUND to OracleAmm ctx) | `FZ2C2kHZAumbmW4fSTgPbFbYYsHEwGEoBNDzVSW5UUCQ` |
| BTC feed account (feedType 0) | `C1XxHfxBp4szTSmoqm5FEggjj122fRCK8Bg2eQCNGzig` |
| ETH feed account (feedType 0) | `8AgGz8bZUrNetkJcZajnBFLRvF8Ur2F2kbuYAhgPszzS` |
| Feed authority (both feeds) | `GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i` (= core oracleAuth, the keeper) |
| ETH reward cfg | `2FMCzrsec1i2ZdXxHyRzfdy7KXSaahBkZCMyauehraEM` |
| ETH reward authority | `FAGAXqJ965gpxLEUK8MK45GcamCFgbgTaTpUkiZD4BWk` |
| ETH quoteVault | `oV788bVs2QTFNY9ej5CjiGtJFL5k7p4fgihxk2e2ee7` |
| ETH targetEscrow | `8gvf4ibnkDRxsdWfXVubMGYSEHkGkyKHsrjSYEZxNwW1` |
| ETH burnSink | `DWkSpSBKGbZv7qH5G3C5whW6tAr4taK5AMCDgAbzsP24` |
| User cross portfolio (long 0.003 BTC + short 0.1 ETH) | `9vtoSvrhv5vw7qt6oUdBw835B4pejrmbjWmie3uz2RMh` (same portfolio as the old BTC user-long) |
| Counterparty (opposite legs, funder net flat) | `Afz1UwaeMBDCJzbm1aTXpvjVbDTo9r2Y76ae4MRnVbb1` |

ETH market params (manifest): tradeFeeBps 2, rewardBps 10000 (100% of fees → wSOL
buy-and-burn via its own reward cfg), initPrice 1,646,790,000 (=$1,646.79), maxMoveBps 100,
oracleAuth = same keeper `Gidoyx…`, funding cfg identical to BTC (packed 405324395992842340).
OracleAmm params (manifest): baseSpread 25bps, minHalfSpread floor **20bps**, impact 5,
maxSkew 5, toxicFlowMax 20, quadImpact 20, crossBeta 5, maxUtil 200% , ewmaDecay 150 slots;
BTC maxInvQty 1345 / maxFillQty 200; ETH maxInvQty 48537 / maxFillQty 7200; maxFeedAge 9000 slots both.
AMM spread floor block: floorBps 20, feedBandBps 78, structuralMinBps 20.

Prize targets (manifest, funded 2026-11-28T23:01–23:02Z): 5 × 84,138,000 atoms = 420,690,000
($420.69): BTC insurance / ETH insurance / vault portfolio / user cross / AMM LP.
Counterparty funded to 51,358,933 atoms (not a prize target).

## 2. On-chain pins (CONFIRMED, read slot 475,139,037)

| Program | ProgramData | Deploy slot | ELF |
|---|---|---|---|
| oracle_amm_matcher `D9P5AejH…` | `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS` | **475,130,783** | 22,760 B real (account padded to maxLen 45,520) |
| feed program `GAtaoDQ8…` | `Ev645RH8k88mVrq8tkV1K7FFq44zFQ15jbsVcbbA3dxZ` | **475,130,703** | 19,824 B |

- **Matcher build identity — SETTLED BY BYTES.** sha256 of the 22,760-byte ELF =
  `6432ea05677fb34b724a0e3aad6fc741bca41d9f9a44b24c01bec34284b58f34`, exactly the cli staging
  record for the **lean 3faf5b3** build (scripts/lean-mainnet-r4-eth.ts:68). ⚠️ Hashing the full
  padded ProgramData account gives `9dd76fac…` (REPIN4's value) — that hash includes 22,760 B of
  zero padding; the true ELF hash is 6432ea05…. **The deployed matcher is the 3faf5b3 build;
  b8208ca0's "automatic fee-on-top / anti-spoof VPIN" is NOT live** (its ctx layout is also
  bigger — 1,744 B / stride 176 — vs the live 1,584 B / stride 160, an independent tell).
- **Feed program identity — SETTLED BY BYTES.** sha256 = `58a6e7533a1923aedcfdea09bc73efce457f1dbbbb455a4b245db2b0758d90c2`,
  exactly the cli record (eth.ts:69). It is the **mock-feed program** (`lean-devnet/mock-feed`):
  a minimal operator feed writer. Feed account = 64 B: `FEED` magic + price E6 + conf E6 +
  publishSlot (32 B) + authority pubkey (32 B, claimed by the first write; later writes need
  that signer). A write with publishSlot in the future reads as stale (error 300) to consumers.
- D9P5AejH… **is** the cli commits' `oracle_amm_matcher` (manifest field `oracleAmmMatcher`,
  same address) — not a different component. The feed program is a separate, second new program.
- The old PropAMM ctx `6A7KGg4L…` still exists (272 B, old matcher-owned) but is **orphaned**:
  the LP portfolio's matcherCtx now points at the OracleAmm ctx (REPIN4), and taker trades
  against the LP via the old path revert (core error 131 invalidMatcher).

## 3. Prize map (CONFIRMED on-chain; cross-checked vs REPIN4 — identical)

| Target | Address | Atoms | Note |
|---|---|---|---|
| BTC insurance | market 1 `4EWHoCLw…` (insurance field) | **84,138,000** | shares also 84,138,000 |
| ETH insurance | market 6 `74R9JRiA…` (insurance field) | **84,138,000** | shares also 84,138,000 |
| Vault portfolio | `4oqFBi5V…` | **84,138,000** equity | flat, no legs |
| User cross | `9vtoSvrh…` | **84,137,777** equity | capital 63,408,396 + lockedMm 20,549,970 + posPnl +179,411 (ETH leg) |
| AMM LP | `FZ2C2kHZ…` | **84,138,000** equity | flat at read time, capital-only |

Total = **420,689,777 atoms ≈ $420.69** ✓ (the 223-atom shortfall vs 420,690,000 is live posPnl
drift on the cross's ETH leg, not a funding miss). Seeded positions (CONFIRMED): user cross =
LONG 3,000 raw BTC (0.003) market 1 + SHORT 100,000 raw ETH (0.1) market 6; counterparty
`Afz1Uwae…` holds the exact opposite (equity 51,325,997 — matches REPIN4's "prize short").
Market 6 OI 100,000/100,000 ✓; market 1 OI grew to 3,800/3,800 (cross 3,000 + LP/smoke flow 800).
Our attack portfolio untouched: 13.0 flat, no legs.

**Conservation (CONFIRMED):** DEX vault SPL = **508,897,288** == DEX vaultBalance ==
C 339,223,645 + I 168,302,088 + R 1,122,140 + S 0 + Rew 249,415. One flagged residual:
DEX-level I (168,302,088) exceeds Σ the two markets' insurance fields (168,276,000) by exactly
**26,088 atoms** — the same +26,088 gap existed pre-expansion (I was 23,026,088 vs a 23,000,000
market), so it is a structural DEX-level adder (dormant market / buffer), not expansion-related
and not a conservation break (the DEX identity itself is exact).

## 4. The extra account — TOP PRIORITY (SOLVED)

Core's TradeWithMatcher CPI to the OracleAmmMatcher passes **[ctx, feed, lpPortfolio]**
(3faf5b3 OracleAmmMatcher op 2, 0-signer). The trailing account in the taker's instruction
(`extraAccounts[0]`) must be **the traded market's pinned feed account from the OracleAmm ctx
slot table** — cli `oracleAmmTradeFresh` (src/lean/refresh.ts:218) reads the ctx, finds the
market's slot, and passes `slot.feedAccount` first; any further trailing accounts are the other
open legs' Market accounts (8774e86+ leg-freshness rule). A wrong/dummy account fails the
matcher's key pin: **error 302 = `adapter.feedMismatch`** (constants.ts:258; instructions.ts:698).

- BTC (market 1) → feed **`C1XxHfxBp4szTSmoqm5FEggjj122fRCK8Bg2eQCNGzig`**
- ETH (market 6) → feed **`8AgGz8bZUrNetkJcZajnBFLRvF8Ur2F2kbuYAhgPszzS`**

Both are feed-program-owned, feedOwner pinned in the ctx = the feed program itself, feedType 0
(Custom). The matcher validates key + owner + (feedId if pinned; live feedId is zero/unpinned),
then reads (price, conf, publishSlot) and enforces: age ≤ maxFeedAge (error 300 feedStale),
conf ≤ maxConfBps of price (301 feedWideConf). Exactly **one leg per instruction (k == 1)**;
a pair trade = two TradeWithMatcher instructions in one tx, the second built with the first
leg's market in `otherLegMarkets`.

## 5. Live OracleAmm ctx `FthTLHqT…` parameters (CONFIRMED, 3faf5b3 layout: slotsBase 304, stride 160)

Header: status 0, seq 8, owner `A3Mu2nQd…` (upgrade authority — **not burned**, params still
mutable by the owner), paused 0, allowedMarkets [1, 6], baseSpreadBps **25**, reduceSpreadBps
**25**, maxSkewBps **5**, impactBps **5**, confMultBps **10,000** (1.0×), maxUtilBps **20,000**
(200%), crossBetaBps **5**, toxicFlowMaxBps **20**, basisSurchargeBps **10,000**, quadImpactBps
**20**, volMultBps **10,000**, ewmaDecaySlots **150**.
Per-market slots: BTC — maxInvQty 1,345, maxFillQty **200**, maxFeedAge **9,000**, maxConfBps
**100**, corrGroup 1, lastFeedPrice $59,386.3325, flowEwmaBiased 995,813 (mild net-sell).
ETH — maxInvQty 48,537, maxFillQty **7,200**, maxFeedAge **9,000**, maxConfBps **100**,
corrGroup 1, lastFeedPrice $1,646.79, flowEwmaBiased 1,000,057 (neutral). volEwma 0 both.
Live feeds at read: BTC feed $59,368.525 conf 0 (≈ the market mark, same-tx coupling visible),
ETH feed $1,647.2875 conf 0.

## 6. Matcher comparison: OracleAmmMatcher (3faf5b3, LIVE) vs PropAMM (retired)

| Dimension | PropAMM (old) | OracleAmmMatcher (live) |
|---|---|---|
| Quote origin | Keeper periodically WRITES quote slots into the ctx; fills read the stored quote | Quote computed **inside the matcher CPI at fill time** from core mark + live feed |
| Reference price | The mark alone (± fixed half-spread 20 bps) | **Worst-of-two**: buy ref = max(mark, feed) + confPad; sell ref = min(mark, feed) − confPad; confPad = conf × confMult (1.0× live; live conf = 0) |
| Spread | Fixed 20 bps half-spread + impact 5 | Dynamic: base 25 / reduce 25 ± A-S skew (≤5) + linear impact 5 + quadratic impact 20 + cross-beta ±5 (corrGroup 1 shared BTC/ETH) + vol EWMA + toxic-flow (VPIN) surcharge ≤20 hit-side only + **basis surcharge = 1.0× \|mark−feed\|/feed** whenever the mark lags the feed |
| Half-spread floor | 20 bps flat | **20 bps structural floor** (base 25 − max cross-hedge discount 5; Init/Update param validation keeps maxSkew + crossBeta ≤ base + reduce ⇒ EV ≥ 0) |
| VPIN / toxic flow | None | 3faf5b3 HAS the flow EWMA (signed taker fillQty/maxInvQty, slot-decayed over 150 slots, widens only the hit side). The b8208ca0 **anti-spoof** anchoring (lastAmmInv/lastAmmSide, 176-stride layout) is **not** in the live build — the live VPIN trusts the quote path's own fill accounting |
| Fee | Core-side 2 bps | Same core-side fee (ETH smoke: 2 bps/leg, 100% → rewardAccrued; ETH rewardBps 10000). **b8208ca0's "automatic fee-on-top" is NOT live** |
| Freshness / sequence | Stored quote + ctx seq; core requires seq == preSeq+1; 150-slot post-ramp pause refuses all quotes | Feed must be ≤ 9,000 slots old AND conf ≤ 100 bps at fill time; same core seq discipline (matcher stores reqSeq); **inventory-increasing fills gated on !paused && !isRamping** (error 600); **inventory-reducing fills are ALWAYS-ON** (even mid-ramp/paused) but clamped by the oracleDiverged guard (604): exec price must stay inside the mark band — no stale-mark exits against the AMM either |
| Fill caps | maxFillQty 200 (BTC) | BTC 200 / **ETH 7,200** per tx; per-market inventory caps (1,345 / 48,537) + portfolio util cap 200% of LP equity across both markets |
| Trust path | Keeper → ctx quotes (keeper IS the price) | Keeper → feed account (feed program, authority = keeper) + keeper → core mark (UpdateOracle, clamped ±100 bps/slot); matcher takes the WORSE of the two for the taker on every fill |

**KEY VERDICT — the stale-mark/dislocation line on ETH: DEAD, and the re-bind kills it on BTC too.**
The old line existed because PropAMM priced off the (clamp-lagged) mark alone. The OracleAmm
prices off max(mark, feed) / min(mark, feed) and then **adds the full mark↔feed divergence as a
basis surcharge** — if the feed tracks spot while the mark lags by D bps, a taker buy pays
≈ spot + D + ≥20 bps floor: the dislocation is charged to the taker, not paid by the AMM.
Because feed and mark are written by the same keeper in the same transaction (see §7), they do
not diverge in normal operation at all (live: BTC feed == mark to the cent). Residual surfaces,
all weather-class or worse: (a) feed fresher than mark is impossible via the keeper's atomic
tx — it would require the keeper to write the feed alone, which only the keeper can do;
(b) if the feed stalls > 9,000 slots the matcher refuses quotes (300) — no fills, no edge;
(c) reducing-side fills stay open during ramps but the oracleDiverged band pins them to the
mark, so a ramp window offers no stale exit. One observation, not a line: the Quote entrypoint
is permissionless — anyone can call it directly to rewrite quote slot 0 and nudge the vol/flow
EWMAs without trading; the EWMAs only widen spreads, so the nudge harms only future takers
(griefing), never the LP's funds.

**Wind-down on market 6: IDENTICAL mechanics.** Same core program, market-generic ops;
market 6 read live: status 0 (active), deficitMode 0, **maxStaleness 9,000, exitWindow 10**,
maxMoveBps 100, funding cfg packed identical to BTC (405324395992842340), tradeFeeBps 2.
StartWindDown gates on market 6's own lastOracleSlot (keeper = same keypair); ForceClosePair
on the cross legs pays the two portfolio owners, never the caller — same as BTC.

## 7. Keeper (CONFIRMED from cli tooling)

- **Same keypair for everything**: `GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i` is market 1
  oracleAuth, market 6 oracleAuth, AND both feed accounts' write authority.
- Two keeper processes (scripts/lean-r4-keepers-start.sh): BTC + ETH price-watching quote
  keepers, same code and cadence family as the BTC keeper (10 bps push threshold, 2 s poll,
  5-min cron backup watchdog, per-market lock files).
- **Coupling**: quote-keeper.ts appends `customFeedWrite` to EVERY UpdateOracle push
  transaction — feed and mark land atomically, same price, same slot. There is no supported
  path that updates one without the other; a staleness window now needs the keeper down past
  9,000 slots for BOTH the core oracle (wind-down gate) and the feed (quote gate) — they share
  one process per market, so a keeper outage stalls both together (wind-down surface unchanged;
  quote surface dies at the same age).
- ETH extras per the expansion commit: an ETH backup crank + ETH reward auction crons.
- Feed-band clamp (44c6b89c) is keeper-client behavior: the keeper clamps the feed it writes
  to within 78 bps of the mark (feedBandBps) — client-side only, not an on-chain check; the
  on-chain protection is the matcher's basis surcharge + conf/age gates.

## 8. Build #4 link (CONFIRMED)

Build #4's core source = **lean commit 3faf5b3** (REPIN4-confirmed; its handleCreateMarket
fee-budget change is what made market 6 creatable — under build #3 the ETH market could not
exist). The same 3faf5b3 is the deployed matcher's build (§2). Lean main's next commit,
**b8208ca0** (fee-on-top + anti-spoof VPIN + 1,744 B ctx), was committed 2026-11-28T23:01:09Z —
minutes before the expansion run — but was **not** the deployed build; if the organizers
upgrade the matcher in place to b8208ca0, the pin to watch is the matcher ProgramData
`A8QXu9i8…`: a new deploy slot + a 1,744-byte ctx (account realloc) are the tells.

## 9. Extension list — sentinel + weather watcher

**Pins (add; all ProgramData accounts):**
- oracle_amm_matcher `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` → PD `A8QXu9i8oto78X3MM473HYKQbXi481NoUSoWuQmSpCyS`, slot **475,130,783**, ELF sha (unpadded 22,760 B) `6432ea05…` — hash the ELF length from the account's real data, NOT the padded account (padded hash 9dd76fac… is the false pin).
- feed program `GAtaoDQ8xE3JabMgcJj79PMwQTZLWfp9eZbJ1sTzR2zX` → PD `Ev645RH8k88mVrq8tkV1K7FFq44zFQ15jbsVcbbA3dxZ`, slot **475,130,703**, sha `58a6e753…`.
- Keep the old matcher pin as a tombstone: trades via ctx `6A7KGg4L…` revert 131 — any sentinel fill path still pointing at PropAMM must be re-pointed, not just re-pinned.

**Sentinel fill path (re-point):**
- LP matcherCtx = `FthTLHqTypgEGyLxHfKrNuvtQD4jaR3XFvfPKfN1xn36`; every TradeWithMatcher against the LP carries trailing accounts **[feedAccount(market), other open legs' Market accounts…]** — BTC feed `C1XxHfxB…`, ETH feed `8AgGz8bZ…`; one leg per instruction; RefreshLeg bundles stay conditional on leg existence.
- Capture math must be re-derived against worst-of-two pricing: trigger logic keyed on mark-vs-spot dislocation no longer maps to fill prices — fills price off max(mark, feed) + basis surcharge + ≥20 bps floor. The +60 bps / 43 bps breakeven model from the PropAMM era does not carry over; Phase-A fork math needs the feed as a second price input.

**Weather watcher (new fields per sample):**
- Market 6 (`74R9JRiA…`): mark, status, deficitMode, lastOracleSlot/oracle age vs its own 9,000 maxStaleness, exitWindow 10, insurance, OI/rawBasis, rewardAccrued (ETH reward pot watch: cfg `2FMCzrse…`, accrued 0.069828 at recon).
- Both feed accounts: price, conf, publishSlot → **feed age** per market (new alert class: feed-age ≥ 4,500 = halfway to the 9,000 quote cutoff; feed-age ≥ 9,000 = AMM quotes dead).
- OracleAmm ctx `FthTLHqT…`: seq, paused, per-slot lastFeedPrice / lastQuoteSlot / volEwmaBps / flowEwmaBiased, LP legs on both markets (LP equity is now a two-market prize: 84,138,000 at recon, flat).
- Prize set is now five: add ETH insurance + user-cross equity (84,137,777 at recon) + counterparty equity (51,325,997); conservation stays DEX-level (SPL == C+I+R+S+Rew, expect the constant +26,088 in I vs Σ markets).
- New alerts: PIN-CHANGE on the two new ProgramData accounts; CTX-OWNER-LIVE (ctx owner is A3Mu2n… and unburned — an oracleAmmUpdate param change or a pause flip is a stand-down event); PAUSED flip on the ctx; market-6 deficitMode flip (same stand-down semantics as market 1); ETH rewardAccrued ≥ 1,000,000 atoms (same $1.00 StartEpoch logic as BTC, own reward cfg).
