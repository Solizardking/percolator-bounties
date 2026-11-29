# DEEPDIVE3 — Percolator Round 4, third attack-surface pass (build #3, 55c167f)

Date: 2026-11-28 (~17:26–19:00 EST). Scope: the surface DEEPDIVE2 did **not** systematically
cover — ELF-level fuzzing on forked mainnet state (W1), the oracle adapter as an independent
trust boundary (W2), the DEX account + cross-program accounting (W3), and matcher/PropAMM
accounting boundary conditions (W4). DEEPDIVE2's six closed lines were not re-run.

Rules honored: mainnet read-only via the dev's Helius helper only; all execution in a local
LiteSVM fork; no mainnet transactions; no signing; the real attack wallet key was never loaded
(the fork harness uses fresh local keypairs mirroring the attack portfolio).

## Pin verification

- **Start** (slot 475,121,153): all four programs match the re-pin #2 dump byte-for-byte —
  core `EUj4…` ProgramData slot 475,099,932 sha256 `14f32676…`; matcher `GVN3…` 475,000,389;
  reward `CH9W…` 475,000,375; adapter `BTJX…` 475,000,360. (`deepdive3/pin-summary.json`)
- **End** (~18:03 EST, slot 475,131,218): **CORE CHANGED MID-PASS — build #4.** ProgramData slot
  475,128,896, ELF sha256 `99de7e3ec771253fc9d0a2b4344a669668424e1024239ee5cc3fa1e322ec6712`,
  still 160,000 B. Matcher / reward / adapter **unchanged** (pin-match true). Build #4 is
  scoped in the dedicated section at the end of this report; every verdict in the W1–W4
  sections is a **build #3** verdict. Alongside the upgrade the deployment was topped up:
  at slot 475,131,218 conservation is still exact, but at SPL = vaultBalance = **508,897,288**
  (C 338,920,882 / I 168,302,088 / R 1,424,903 / S 0 / totalRewards 249,415) vs 141,243,488 at
  the start of the pass — same DEX and market (magics, admin, mint, vault PDA identical;
  R unchanged), larger seeded balances. No mainnet transactions were sent in this pass and
  the attack wallet/portfolio are untouched by any of this.

Fork state: 44 accounts at slot 475,121,635 (`deepdive3/fork_state.tsv`), including all four
programs + ProgramData, the DEX, all 5 markets, all 17 portfolios, the PropAMM ctx, the reward
cfg, the vault SPL account, and the reward quoteVault / targetEscrow / feeVault token accounts.

## Structural findings that reframed two workstreams

1. **There is no separate DEX program.** The "DEX" account `6ogqEo6q…` (208 B) is owned by the
   core program `EUj4…`. W3 is therefore the core program's DEX-state handlers + CPI paths
   core ↔ matcher ↔ reward ↔ SPL token. DEX live fields: admin = upgrade authority
   `A3Mu2n…`; quoteMint = USDC; feeVault `2tsVGZ…`; createFee 0; vaultBalance 141,243,488;
   C 116,622,406 / I 23,026,088 / R 1,424,903 / S 0 / totalRewards 170,091.
2. **The oracle adapter is deployed but unused by this deployment.** Zero adapter-owned
   accounts exist on mainnet, and market 1's `oracleAuth` is the plain keeper keypair
   `GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i` — not an adapter "orac" PDA.
3. **Market 1's `rewardRecipient` is the reward module's `rewm` PDA** (`5sLxvx…` =
   PDA(["rewm", cfg], reward program), bump 255, verified by derivation) — core's ClaimReward
   is reachable only through the reward program's PDA-signed CPI, as DEEPDIVE2 found.
4. **Four sibling markets share the DEX vault** (ids 2–5, all OI 0; insurance 0 / 7,114 /
   7,116 / 11,858; Σ market insurance == DEX totalInsurance exactly). Conservation is
   DEX-global, so the fuzz oracle covers cross-market leaks too.
5. Live market-1 params at fork: mark 59,290,857,500 E6; oracle age 2,460 slots (fresh vs
   maxStaleness 9,000); maxMoveBps 100; imBps 1000; mmBps 600; tradeFeeBps 2; rewardBps 10,000
   (100% of trade fees route to rewardAccrued); OI 3800/3800; activeLegs 4.

---

## W1 — ELF-level fuzzing on forked mainnet state — **NO VIABLE LINE (build #3)**

Harness: `deepdive3/fuzz2/src/main.rs` (LiteSVM 0.18.2) — the **actual landed build #3 ELFs**
and the real mainnet accounts at slot 475,121,635, with the attack portfolio mirrored by two
fresh local portfolios (13,000,000 deposited each through the real instruction path; the real
attack keypair was never loaded). Oracles checked **after every transaction**:
(a) conservation — vault SPL == DEX.vaultBalance == C+I+R+S+totalRewards; Σ market insurance
== totalInsurance; residual gap (totalResidual − Σ market realizedPool) and capital gap
(totalCapital − Σ portfolio capital+lockedMm) invariant vs baseline;
(b) capture — attacker net (token balances + portfolio equities incl. posPnl) above the
post-setup baseline of 40,000,000 (26,000,000 capital + 14,000,000 tokens).
Baseline check on the untouched fork: all identities exact (residual gap 0, capital gap 0).

**Generator**: weighted mix over all 24 core ops, matcher ops 0–2 (incl. raw quote writes
with adversarial seq/prices), reward StartEpoch, slot warps (incl. +9,001 past staleness),
and fresh receipt/ctx account creation; amounts drawn from a 26-value boundary pool (0, 1, 2,
199/200/201, 999,999 / 1,000,000 / 1,000,001, 13,000,000, 23,000,000, 2^32±, 2^53, u64::MAX−1,
u64::MAX); victims drawn from all 17 live portfolios (prize long/short, LP, vault portfolio);
forged-authority attempts included throughout (modeled as missing-signer rejections where no
keypair exists, exactly as on-chain).

**Coverage (two independent seeds)**: 40,000 sequences (1–10 actions each), **206,757
transactions submitted, 38,323 accepted (18.5%), 0 oracle hits.** A third run with a repeated
seed reproduced the first campaign's counts exactly (103,315 txs / 19,125 ok) — the harness
is deterministic, and that run also proves the second campaign loaded build #3 bytes before
the mid-pass ELF overwrite (see build #4 section).

**Targeted deterministic tests** (all against landed bytes; expectations from the source
derivations in W2–W4):
- **T1 fills**: qty 199 → 199; 200 → 200; 201 → 200; u64::MAX → 200; 1 → 1. LP equity delta
  +21,345 on the 200 fill (spread − fees, as modeled). Conservation clean after every fill.
- **T3 seq wrap**: raw PropAmmQuote with seq = u64::MAX accepted on the LP ctx; a subsequent
  TradeWithMatcher still settles (core requires seq == preSeq+1 in wrapping arithmetic).
- **T5 insurance minting**: a 999,999 first deposit into a *fresh receipt* succeeds — the
  MIN_FIRST_INS_DEPOSIT gate is market-global (totalInsShares == 0), and market 1 already
  has 23,000,000 shares. Minting is exactly pro-rata (999,999 → 999,999 shares; +1,000,000 →
  +1,000,000; +1 → +1 at par NAV). No rounding edge at par; at non-par NAV the floor favors
  the pool, and NAV-moving sequences in the fuzz found no exception.
- **T6 insurance withdraw**: immediate withdraw after a deposit reverts (error 118, the
  deposit-bucket lock); after warping +200 slots the full withdraw succeeds and attacker net
  returns to **exactly** baseline — a zero-loss, zero-gain round trip.
- **T7**: reward StartEpoch at live values reverts 408 (belowMinBatch), confirming DEEPDIVE2
  on landed bytes.
- **T13 wind-down (payoff side of the BLOCKED line)**: open a bilateral 200/200 pair → warp
  +9,001 slots → permissionless StartWindDown succeeds → ForceClosePair at +0 reverts
  (error 117, settle delay) → at +11 it succeeds → ForceClosePair on the **seeded prize pair**
  also succeeds. Attacker net after everything: −4,744 (own open/close fees + funding only);
  conservation exact throughout. The path pays leg owners only, exactly as derived — it
  becomes a capture line only if a leg we own is in profit at wind-down, which needs the
  non-schedulable keeper-silence precondition (DEEPDIVE2: BLOCKED stands).
- **T15**: TradeWithMatcher with the primary market duplicated in extra accounts reverts
  (error 109) — no double-settle of one market in a single instruction.
- **T16 forged-authority battery** (all rejected on landed bytes): UpdateOracle with attacker
  as oracleAuth (102), SweepSurplus with attacker as DEX admin (102), ClaimReward with
  attacker as recipient (102), Liquidate on the healthy prize long (116 positionHealthy),
  ForceClosePair outside wind-down (101), StartWindDown on a fresh oracle (105),
  UpdatePropAmm on the LP ctx with forged owner (111 ownerMismatch), RefreshLeg forceHaircut
  on the prize long with forged owner (111).
- **Operational finding**: RefreshLeg reverts `legNotFound` (125) on a portfolio with no leg
  on that market — a flat portfolio cannot be refreshed. Any execution harness that bundles
  RefreshLeg unconditionally before a first fill will fail its own transaction; refresh must
  be conditional on leg existence (the fuzz generator was corrected for this mid-pass).

**Verdict:** across ~207k adversarial transactions against the real ELFs and real seeded
state, no sequence broke conservation and no sequence made the attacker a single atom.
Combined with the W2–W4 derivations, build #3 has **no VIABLE line** in the covered surface.

## W2 — Oracle adapter deep pass — **DEAD (and inert live)**

Source: `lean-src/Percolator/OracleAdapter.lean` (the genesis-pinned adapter ELF has never been
upgraded; slot 475,000,360).

- **Init (op 0)** is gated: the admin signer must equal the bound market's `marketAdmin`
  (for market 1: the upgrade authority). Nobody else can create an adapter config for this
  market. Init pins feed account key + owner, percProg, market, maxFeedAge, maxConfBps,
  fundingBpsPerStep (each ≤ 10,000), optional Pyth feed-id and quote-feed pins.
- **Crank (op 1)** is permissionless but fully pinned: cfg must be adapter-owned, exactly
  352 B, magic `OADP`; market key == cfg.market; program key == cfg.percProg; feed key ==
  cfg.feedAccount and feed owner == cfg.feedOwner. The caller cannot substitute a feed.
  Per-type validation: Custom FEED (magic, 0 < price ≤ MAX_PRICE, publishSlot within
  maxFeedAge slots); Pyth PriceUpdateV2 (discriminator, verification level Full, optional
  feed-id pin, non-negative i64 price, publishTime within maxFeedAge seconds with ≤ 30 s
  future tolerance, postedSlot ≤ current slot, exponent scaling with overflow checks);
  Chainlink OCR2 (discriminator, version 2, latest transmission, non-negative i128, slot
  freshness); Switchboard (discriminator, ≥ 1 sample, non-negative i128, slot freshness).
  Confidence clamp: conf ≤ price × maxConfBps / 10,000 else reject (or hybrid fallback).
  Optional quote leg (base/quote ratio) is validated just as strictly, never stale-allowed.
- **EWMA**: with alphaBps > 0 the pushed price is `ewmaBlend(prevEwma, validatedPrice,
  alphaBps)` — a blend of validated feed prices only; it cannot inject an arbitrary mark.
  **PushEwmaMark (op 3)** is admin-signed, hybrid-mode only, one push per slot, clamped to
  ±ewmaMaxDevBps of the previous EWMA. **BurnAdmin (op 4)** permanently zeroes the admin.
- **Step clamp**: the crank computes the new mark through `computeCrankStep` — fast-snap only
  when the market is completely empty (OI and rawBasis both zero), otherwise the same
  slot-paced maxMoveBps clamp core enforces; adapter-supplied funding is forced to 0 when
  the market's own fundingCfg is non-zero (market 1's is: 405324395992842340).
- The crank reaches core only by CPI-signing `UpdateOracle` with the `["orac", cfg]` PDA —
  which core accepts **only if that PDA is the market's oracleAuth**. Market 1's oracleAuth
  is the keeper keypair, not any adapter PDA.

**Verdict:** even a fully attacker-controlled adapter config (impossible here — init needs
the marketAdmin's signature) could not move market 1's mark, timestamp, or EWMA inputs,
because core does not trust this adapter for this market. The adapter is not in the live
trust path. **DEAD.**

## W3 — DEX account + cross-program accounting — **DEAD**

Surface derived from `Program.lean` (core ops 0–23) and `RewardModule.lean`:

- **CPI map.** core → SPL token: vault transfers signed with the `["vault", dex]` PDA seeds
  (deposit/withdraw collateral, insurance in/out, ClaimReward, SweepSurplus). core → matcher:
  unsigned CPI-out quote inside TradeWithMatcher; the returned header/quotes are validated
  core-side (magic `MRET`, status 0, `seq == preSeq + 1` wrapping, 0 < execPrice ≤ MAX_PRICE,
  0 < fillQty ≤ maxQty, limitPrice by true direction). reward → core: PDA-signed ClaimReward
  from SettleEpoch. adapter → core: PDA-signed UpdateOracle (inert, see W2). core → reward:
  **none** — the reward program pulls; core never pushes.
- **Fee split (`creditTradeFee`)**: `rewFee = floor(totalFee × rewardBps / 10,000)`,
  `insFee = totalFee − rewFee` — the two parts sum to the fee by construction; at the live
  rewardBps = 10,000 the reward leg takes the fee exactly. No rounding residue, no
  double-count: totalRewards and the market's rewardAccrued move together, once.
- **ClaimReward (op 21)**: signer must equal the market's immutable `rewardRecipient` (the
  rewm PDA); destination ≠ vault; amount ≤ rewardAccrued (0 in data = all); triple debit
  (rewardAccrued, totalRewards, vaultBalance) then one vault-signed transfer. Exact.
- **Surplus (S)**: sources are only resolved-market dust and orphan insurance from
  share-less markets (`sweepResolvedDust`). **SweepSurplus (op 20)** requires the DEX admin's
  signature (upgrade authority), pays only the DEX-pinned feeVault, amount ≤ S. Live S = 0,
  so any sweep reverts today regardless of signer. Market 1 cannot be resolved by anyone:
  ResolveMarket requires wind-down status plus zero OI / rawBasis / activeLegs, and the
  prize legs (OI 3800/3800, 4 active legs) keep it unresolvable.
- **SetPortfolioMatcher (op 22)**: owner-signed, binds any ctx key unvalidated — but it
  endangers only the binder's own fills (validateMatcherLeg still enforces price/fill/limit
  bounds core-side). The only prize-bearing binding is the LP's, to the genuine PropAMM ctx.
  No victim exists to exploit.
- **The $23 vault portfolio** (`4oqFBi…`) is a plain core portfolio whose owner is its own
  keypair holder; every value-moving op on it (withdraw, trade, matcher-bind) requires the
  owner's signature. No DEX-side path reaches it.

**Verdict:** no prize is reachable from the DEX side without core's guarded handlers, and
every guarded handler checks the right signer. Residual/surplus and totalRewards accounting
are exact at live scale. **DEAD.**

## W4 — Matcher / PropAMM boundary conditions — **DEAD (accounting-correct)**

Source: `Matcher.lean` + `Program.lean` prep/settle loops; empirical confirmation in W1
targeted tests T1–T3, T15 (see W1 section).

- **Fill quantity**: `fillQty = min(maxQty, maxFillQty)` — the live maxFillQty is 200 raw
  (0.0002 BTC). qty 199 → 199; qty 200 → 200; qty 201 or u64::MAX → exactly 200, no overflow
  (all multiplications are mulDiv/checked). There is no LP-capital bound inside the quote;
  LP margin sufficiency is enforced in `tradeCore` and failure reverts the whole transaction
  atomically — no partial state.
- **Price**: impact `floor(fillQty × impactBps / 1,000,000)` = 0 at live params (200 × 5),
  so the effective spread is exactly halfSpreadBps = 20 bps, clamped above by the market's
  maxMoveBps = 100. execPrice = mark ± floor(mark × effBps / 10,000); the sell side floors
  at 1. Core re-validates every quote (seq freshness, price band, limit price) — the matcher
  cannot overfill, underfill silently, or move the settle price outside the band.
- **Partial fills** leave no residue: an unfilled remainder simply does not execute; no
  obligation, credit, or dust is recorded anywhere.
- **ctx state transitions**: Quote is the only writer of the quote slots during a fill, and
  it runs inside the same instruction as settlement; `seq` increments per quote (wrapping
  at u64::MAX is safe — core requires `seq == preSeq + 1` in wrapping arithmetic, tested in
  T3). Params change only via owner-signed UpdatePropAmm; the market allowlist is immutable
  after init and enforced per leg.
- **Ordering vs oracle updates**: the mark is read from the market account during the prep
  phase of the same transaction, so an UpdateOracle earlier in the tx is fully reflected —
  there is no stale-quote window. While the market is ramping (≤ 150 slots after a ≥ 50%
  maxAllowed move or a bankruptcy stamp), the matcher refuses every quote (`isRamping`
  computed core-side from `lastRampSlot`), confirming DEEPDIVE2 from the matcher side.
- **Multi-leg / duplicate markets**: prep enforces non-duplicated accounts (dup marker
  rejection) and distinct market ids across extra legs; the primary market cannot be
  smuggled in twice (T15).

**Verdict:** boundary quantities clamp exactly, partial fills are stateless, quote freshness
is atomic with settlement. **DEAD.**

---

## BUILD #4 — landed mid-pass, re-scope (core only)

At the end-pin re-verification the core ProgramData had moved: **slot 475,128,896, sha256
`99de7e3e…`, 160,000 B, 11,394 insns** (build #3: 11,384). Matcher, reward, and adapter ELFs
are byte-identical to their pins. Artifacts: `deepdive3/build4/` (build #4 ELF, end pin
summary, end fork state, `match_builds.py`).

Normalized cross-build function matching (same method as DEEPDIVE2): **82 of 84 functions are
byte-identical** after normalization. Exactly two changed:

- **fn@10137: 496 → 486 insns.** Called only from the entrypoint (a top-level handler). Its
  constant fingerprint (Dex size 208 + Market size 416 checks, 1e12 cap, 1,000,000, heavy
  invalid-params density) is consistent with **CreateMarket** — an admin-gated init path with
  no live-prize relevance. (Identification by fingerprint, not by symbol; treat as probable.)
- **fn@828: 259 → 279 insns.** A shared helper (reached via fn@1371 from several handlers).
  Its fingerprint (market realizedPool offset 216, the 150-slot ramp constant, BPS-denominator
  math) is consistent with the **leg settle/refresh path**. This one touches the live trade
  surface.

**Re-scope consequences.** All W1–W4 verdicts above are build #3 verdicts, established
against build #3 bytes (the fuzz campaigns and targeted tests ran before the upgrade landed;
the duplicate-seed determinism check proves the second campaign also executed build #3
bytes). For build #4: W2 carries over in full (adapter program byte-identical, and the
adapter was never in the trust path). The matcher-side half of W4 and the reward conclusions
carry over (those ELFs are byte-identical). The core-side handlers are identical except the
two functions above — so the insurance, wind-down, oracle, sweep, and claim verdicts carry
over provisionally, **except** anything flowing through the changed settle/refresh helper:
the refresh/settle path on build #4 is **not covered** by this pass or by DEEPDIVE2 and
needs a byte-level re-derivation (and a fork re-run of T1/T13 + a fuzz campaign against the
build #4 ELF) before the stale-mark line is trusted on build #4. Any live executor pinned
to build #3 (e.g. an always-on sentinel) should treat this upgrade as a halt-and-re-pin
event, per the standing upgrade-watch protocol.

---

## Overall verdict

**No VIABLE capture line exists in the surface DEEPDIVE3 covered on build #3** — and that
surface is now the whole board: DEEPDIVE2's six lines plus this pass's fuzzing (207k txs,
zero oracle hits), the oracle adapter (DEAD — not in the trust path), DEX/cross-program
accounting (DEAD — exact, admin/owner-gated everywhere it matters), and matcher boundary
conditions (DEAD — clamps exact, fills stateless, quote freshness atomic). The only lines
left standing are the two the dev's vector map already carries as weather bets, both
re-confirmed here from the payoff side: the **stale-mark dislocation** (economics unchanged;
binding constraint is the keeper's 2 s / 10 bps discipline) and the **wind-down contingency**
(T13 proves every step executes on landed bytes and pays owners only — it captures only if
we hold a profitable leg when a ≥ 9,000-slot keeper silence occurs, a precondition nobody
can schedule). Build #4 (core-only, two functions changed, one in the settle/refresh path)
re-opens exactly one question — the refresh/settle helper — and that is a re-derivation
task, not a new attack surface.
