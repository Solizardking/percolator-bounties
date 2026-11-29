# PERIPHERAL — Percolator Round 4: the two remaining peripheral surfaces

**Date:** 2026-11-28 (~18:00 EST). **Mode:** read-only — source analysis on the pinned
`lean-src/` line, live-state decode from the DEEPDIVE3 fork snapshot (slot 475,121,635),
exact integer arithmetic. No transactions, no signing.
**Pin:** live core = organizers' 55c167f build (ProgramData slot 475,099,932, sha
`14f32676…`). Build-delta note: the **reward program has never been upgraded**
(ProgramData slot 475,000,375, genesis), so genesis `RewardModule.lean` *is* the landed
bytecode's source. The core handlers relied on below (`UpdateOracle`, `RefreshLeg`,
`Trade`, `creditTradeFee`) are byte-identical genesis → build #3 per DEEPDIVE2's
normalized cross-build matching (only `DepositInsurance`/`WithdrawInsurance` changed).

## Verdicts

| Item | Surface | Verdict |
|---|---|---|
| 1 | Reward module quoteVault / burn-auction extraction | **DEAD** — epoch cannot start (pot $0.170 < $1.00 gate), and the gap cannot be funded by an attacker at better than ~11:1 negative carry. First-epoch pricing is genuinely miscalibrated for wSOL (see §1.4) but unreachable. |
| 2 | Keeper/crank forcing of a stale/skewed mark | **DEAD** — the mark has exactly one writer, the keeper keypair, via a signer-checked, clamped instruction. No permissionless path stamps a ramp, injects funding, or redirects PnL. |

---

## Item 1 — Reward module (`CH9WNijiS9p6bKfSEgpHXujAJuxUJ29rgynZuZst9Utv`)

### 1.1 Live cfg, decoded from chain bytes (cfg `5CjsnHViXk6Nvj8hoGSW54W9YhggxzTggMsHitRxbAzx`)

| Field | Value |
|---|---|
| burnMode | **1** (wSOL dead-sink — SPL forbids `Burn` on NativeMint) |
| quoteMint / decimals | USDC `EPjFWdd5…` / 6 |
| targetMint / decimals | **wSOL `So11111111111111111111111111111111111111112`** / 9 |
| quoteVault | `EevSNcptzjhT7dxBgaLVTX4xFYzQn896aQApYkxMZwDL` (owner = rewm PDA `5sLxvx…`), balance **0** |
| targetEscrow | `9jawqiCjVmtvyp3SM2QFwgfpYrRBewPuCt7YrbQWAXR`, balance **0** |
| burnSinkTok | `4vHUQ56iuHCjYhcT99K6aU7MV6vtF8b8Bi3L2CoBJsE3` (init-validated: mint wSOL, owner rewm PDA, ≠ escrow/quoteVault) |
| epochSlots | **32** (the minimum — a ~13 s bidding window) |
| minBatchQuote | 1,000,000 atoms (**$1.00**) |
| reserveRateE6 | 1,000,000 → `B_virt = ceil(Q × 10⁶ / 10⁶) = Q` lamports per epoch |
| activeEpochId / activeQuote / rollover / pendingClaims / all-time totals | **all 0 — no epoch has ever run** |
| Pot available today | market-1 `rewardAccrued` 170,091 ($0.170) + rollover 0 |

### 1.2 The full path — who keeps what (every flow traced in `RewardModule.lean`)

1. **Accrual (core side):** trade fees only. `creditTradeFee` splits each trade's fee by
   the market's immutable `rewardBps` = 10,000 → 100% of the 2 bps trade fee lands in
   `m.rewardAccrued` + DEX `totalRewards`. No other writer exists.
2. **StartEpoch (op 1, permissionless):** requires `cfg.activeQuote == 0` and
   `rolloverQuote + pulled ≥ minBatchQuote`, else reverts `RErr.belowMinBatch` (408).
   `pulled` is the **balance delta of its own PDA-signed core `ClaimReward` CPI**, which
   moves exactly `m.rewardAccrued` USDC from the DEX vault to quoteVault (core
   triple-debits `rewardAccrued`, `totalRewards`, `vaultBalance`; signer must be the
   market's `rewardRecipient` = the rewm PDA). Epoch pot `Q_e = rollover + pulled`;
   `B_virt = ceil(Q_e × reserveRateE6 / 10⁶)`; window `[slot, slot+32)`.
3. **SubmitBid (op 2, permissionless):** bidder-signed transfer of **wSOL** into
   targetEscrow, credited by **measured escrow balance delta** (fee-on-transfer safe).
   Irrevocable; receipt-bound to (cfg, epoch, bidder). No minimum bid (`amount > 0`,
   `received > 0`).
4. **SettleEpoch (op 3, permissionless, `curSlot ≥ endSlot`):** first the burn — one CPI
   moving **all** `totalBids` wSOL from escrow to the dead sink (mode 1) — and only then
   the state commit: `quotePaid = floor(Q_e × B_e / (B_e + B_virt))`,
   `rollover = Q_e − quotePaid`, `pendingClaims += quotePaid`, reserve rate recalibrated
   once. A failed burn CPI reverts the whole transaction (explicit `rc == 0` require +
   Solana atomicity), so settle-without-burn and partial burns are impossible, and
   `ClaimQuote` (which requires `settled == 1`) can never precede the burn.
5. **ClaimQuote (op 4, bidder-signed):** pays `floor(Q_e × b_i / (B_e + B_virt))` USDC
   from quoteVault to the receipt's bidder only; receipt is closed (`MAGIC_CLOSED`) and
   its rent refunded (bidder's own rent back). Per-epoch `claimedQuote ≤ quotePaid` is
   enforced, and floor super-additivity gives `Σ payouts ≤ quotePaid ≤ Q_e` — the
   residual floor dust (< 1 atom per bidder) stays in quoteVault under `pendingClaims`
   accounting with no sweep instruction anywhere in the program.

**Cross-surface check:** no reward instruction touches insurance, collateral, or LP
funds. The only value source is the pot itself (DEX `totalRewards`); the only sink is
the wSOL dead sink. Extraction from *any other* surface through this module: none.

### 1.3 Gate 1 (dispositive today): the epoch cannot start, and the attacker cannot fund it

- Pot $0.170 < $1.00 → `StartEpoch` reverts `belowMinBatch`. Shortfall: 829,909 atoms.
- **Self-funding via trades:** the only inflow is 2 bps of real trade notional. Closing
  an $0.83 gap needs ≈ $4,150 of fee-bearing volume. The only counterparty is the
  PropAMM (maxFillQty 200 raw ≈ $11.86/fill): ≈ 350 max fills ≈ 175 round trips. Each
  round trip costs ~40 bps of half-spread (paid to the LP) + 2×2 bps fees to accrue
  2×2 bps into the pot — **≈ $9.13 of cost to place $0.83 in the pot**, against a
  maximum gross recovery of $0.73 (see §1.4) minus the $0.20 wSOL bid → **net ≈ −$8.59**.
  (Assumes both open and close fees accrue to the pot — the reading most favorable to
  the attacker; it still fails by ~11:1.)
- **Donations are stranded, never counted:** USDC sent directly to quoteVault is
  excluded by construction — StartEpoch measures only its own ClaimReward delta
  (`pulled = postQ − preQ`), and claims are capped by accounting
  (`claimedQuote ≤ quotePaid`, `pendingClaims`), so donated balance is unclaimable
  forever (the program has no withdrawal/sweep). wSOL donated to targetEscrow is not
  credited to any receipt (bids credit only the delta inside the bidder's own
  SubmitBid) and settle burns only the accounted `totalBids` — surplus sits in escrow
  permanently. Donations to the DEX vault SPL account enter no accounting bucket.
- **Organic funding:** zero. Market volume is nil (OI static 3800/3800; zero fills
  across four execution windows). No third party is accruing fees.

### 1.4 The honest nuance: IF an epoch ever ran, the first one is mispriced

`reserveRateE6 = 1,000,000` prices the virtual reserve at **1 lamport per micro-USDC**
($1,000/SOL). At SOL ≈ $70.50 the fair rate is ≈ 14.18 lamports per micro-USDC — the
reserve is ~14.2× too thin. Exact arithmetic at the minimum pot (Q = B_virt = 1,000,000):

- **Sole bidder, optimal size:** bid 2,765,501 lamports (0.00277 SOL, cost **$0.195**) →
  payout `floor(Q·b/(b+B_virt))` = 734,431 atoms = **$0.734** → gross **+$0.54 per $1 pot**.
- **Wash / split bids:** worthless — uniform price is order- and identity-independent;
  splitting only loses floor dust (source Theorem 3/5: payouts are super-additive in
  aggregate, spam bids strictly dilute).
- **Empty-epoch rate grind:** a zero-bid settle pays nothing, rolls the full pot, and
  **halves** `reserveRateE6` (floor 1,000). After k empty epochs a 10×B_virt bid takes
  909,090 atoms ($0.909) of a $1 pot for a bid costing $0.705 → $0.0007 (k = 0 → 10).
  Each grind step costs only settle tx fees — but every step is behind Gate 1: the
  *first* epoch must start before any settle can happen.
- **Self-correction caps the leak at one epoch:** a healthy settle
  (`B_e ≥ B_virt`) resets the rate to the realized clearing rate, and the rollover
  ($0.27 after an optimal first extraction) is below `minBatchQuote`, so a second
  epoch needs fresh fee accrual anyway.

This is an organizer mispricing that only pays out of a pot the attacker cannot fill.
Under the zero-loss rule it is not a line; it is a **watch note**: if `rewardAccrued`
ever crosses 1,000,000 atoms through organic flow, re-run this arithmetic before
anyone else notices the epoch can start (a prepared actor can StartEpoch + SubmitBid
in one transaction, settle ≥ 32 slots later, then ClaimQuote).

### 1.5 Edge cases — all closed

- **Zero-bid epoch:** `quotePaid = 0`, no burn CPI (guarded by `totalBids > 0`),
  rollover = full pot, rate halves. Settler gains nothing.
- **Bid at exactly minBatchQuote:** `minBatchQuote` gates the *pot*, not bids. A
  1-atom bid against Q = B_virt = 10⁶ pays `floor(10⁶/(10⁶+1)) = 0`.
- **Epoch-boundary timing:** SubmitBid requires `curSlot < endSlot`; SettleEpoch
  requires `curSlot ≥ endSlot`. No slot satisfies both; uniform pricing makes
  intra-window ordering irrelevant. No boundary race, no settle front-run (settle is
  deterministic in (Q, B_e, B_virt) and permissionless).
- **Burn failure / partial burn:** single full-amount CPI before commit; failure
  reverts everything; epoch stays open and retryable with bids intact (§1.2.4).
- **Mint confusion (USDC vs wSOL legs):** every account is pinned in cfg at
  admin-signed `InitReward` (quoteMint must equal `dex.quoteMint`; vault/escrow/sink
  validated for mint + rewm-PDA ownership + distinctness) and re-checked by pubkey in
  every handler; transfers are `transferChecked` with the cfg-pinned mint and
  decimals. Leg-swapping or a lookalike mint cannot be substituted.
- **Overlapping epochs:** a new epoch cannot start while one is active
  (`activeQuote > 0` → `epochActive`), but old-epoch claims stay payable during a
  later epoch — safely, because each claim is capped by its own epoch's `quotePaid`
  and the shared `pendingClaims` ledger keeps total payouts ≤ total pulled.
- **Receipt rent:** ClaimQuote refunds the BidReceipt's lamports to its bidder — the
  bidder's own rent returned, not a protocol leak.

**Item 1 verdict: DEAD.** Gates, named: (i) `handleStartEpoch`'s
`totalPot ≥ minBatchQuote` require (`RErr.belowMinBatch`) with the pot sourced
exclusively from `rolloverQuote` + the ClaimReward-pulled `rewardAccrued`;
(ii) `creditTradeFee` is the only `rewardAccrued` writer — 2 bps of real trades,
~11:1 negative carry to self-fund; (iii) delta-measured pulls and bids make every
donation path stranded. The §1.4 mispricing is real but sits behind all three.

---

## Item 2 — Forcing a stale/skewed mark without a real BTC move

### 2.1 (a) How the mark actually updates — trust chain

```
Coinbase + Kraken BTC/USD spot          (off-chain; keeper polls ~2 s,
        │                                pushes on ≥ ~10 bps drift;
        │                                5-min cron backup)
        ▼
Keeper keypair  GidoyxeAwxEJNFf35QXosmQq8ZPm13csVBRmciAxGw7i
        │  signs  (== market-1 `oracleAuth`, stored in the market account)
        ▼
CORE  EUj4Jj8SY3MpkboazJWLeUMmZjCAwwaUhkAGXZQNfLnB  ·  UpdateOracle (op 4)
        │  checks: signer == mkt.oracleAuth · status ACTIVE · strictly
        │  1 step/slot (curSlot > lastOracleSlot) · 0 < price ≤ MAX_PRICE
        │  clamp: |Δ| ≤ maxAllowed = mark × maxMoveBps (100 bps; halved to
        │  50 bps on consecutive-slot pushes) · fundingCfg ≠ 0 ⇒ external
        │  funding rejected (fundE6 must be 0), built-in funding computed
        │  from premiumEwma inside the remaining budget
        │  effects: K_L/K_S ADL settlement of the move · premiumEwma update ·
        │  lastRampSlot stamp if |Δ| ≥ maxAllowed/2 · markPrice, lastOracleSlot
        ▼
Market account  4EWHoCLweWAbb1DZ2sUfLRLnL9xvNJEwhnekaV7qthAp
        markPrice / lastOracleSlot / premiumEwma / lastRampSlot
        │
        ├─► TradeWithMatcher prep: reads mark + isRamping in the same tx
        ├─► tradeCore opens: checkOracleFresh (age ≤ maxStaleness = 9000)
        ├─► Liquidate / RefreshLeg: settle against K accumulators
        └─► WithdrawCollateral: all-legs freshness gate

Rotation: UpdateMarketAuth (op 3), signed by marketAdmin
A3Mu2nQdjJXhJkuUDBbF2BdvgDs5KodNE9XsetXNMrCK (upgrade authority), can replace
oracleAuth. Nobody else can.

NOT in the path: oracle adapter BTJX41YamU8Y74FCcUGMGbjxwamrc2artBUvViF9Tyoz.
Zero adapter-owned accounts exist on mainnet; market-1 `oracleAuth` is the raw
keeper keypair, NOT the adapter's ["orac", cfg] PDA, so the adapter's
PDA-signed UpdateOracle CPI would fail core's requireKeyEq even if an adapter
config existed — and creating one needs marketAdmin's signature on Init
(DEEPDIVE3 W2). Core reads no Pyth/Chainlink/Switchboard account for this
market: the price arrives inside the keeper's signed instruction data.
```

**Reconciliation with DEEPDIVE3 W2:** the adapter is a *parallel, unused* oracle
front-end. The live mark path is keeper → core directly. There is no feed account
to spoof, substitute, or go stale on-chain; the only trust assumptions are the
keeper key and the venues it polls off-chain.

### 2.2 (b) The 150-slot ramp pause — who can trigger it, what it costs, what stays open

`lastRampSlot` has exactly three writers in the core, none attacker-reachable:

1. **`handleUpdateOracle`** — stamps when the keeper's own push moves
   `diff ≥ maxAllowed >>> 1` (≥ 50 bps of band at dt ≥ 2; ≥ 25 bps at dt = 1).
   Keeper-signed; an attacker cannot invoke it at all.
2. **`settleAndRefreshLeg`** — stamps when a leg settles a firewall loss that
   produces a shortfall or reduces `insFronted` (a bankruptcy-adjacent event).
   Reaching it requires a genuinely underwater leg, which requires a prior
   keeper-pushed adverse move (DEEPDIVE2 §2: ≳ 10% against a max-leverage leg).
   Refreshing a healthy leg stamps nothing (the write is conditional on the
   loss branch).
3. **`handleUpdateOracle` empty-market fast-snap** — *clears* the stamp; also
   keeper-only, and the market is not empty (OI 3800/3800).

**Cost to an attacker: there is no price — the instruction surface doesn't exist.**
Spamming RefreshLeg/Liquidate cannot stamp a ramp on healthy state; moving real
BTC on Coinbase + Kraken enough to make the keeper push ≥ 25–50 bps in one step is
just "a real BTC move," which is the excluded premise (and the standing stale-mark
line already prices exactly that weather).

**What the pause does and doesn't close** (while `curSlot − lastRampSlot ≤ 150`):
- PropAMM refuses **all** quotes — opens and closes (core computes `isRamping`
  into the quote request; DEEPDIVE2/W4). The matcher fill path is fully shut.
- Core `realizeWinnerPnl`'s *fronting* branch is disabled — moot live
  (`maxFrontBps = 0`); the realizedPool realization path is not ramp-gated.
- Direct core `Trade` (op 11) is **not** ramp-gated — but it requires **both**
  portfolio owners' signatures (`requireSigner ownerL; requireSigner ownerS`),
  executes through the same `tradeCore` with spread clamped to `maxMoveBps` of
  the *current* mark, and the only standing counterparty (the LP) trades solely
  through the matcher. There is no permissionless fill against any victim during
  a pause — or outside one.
- Keeper pushes continue during a pause (each ≥ half-band push re-stamps), so a
  fast market extends the pause keeper-side; an attacker cannot extend it.

### 2.3 (c) Crank census — every permissionless instruction, and what it can move

Core ops 0–23 by signer posture (genesis source; dispatch-verified):

| Op | Instruction | Posture |
|---|---|---|
| 0 InitDex, 1 UpdateCreateFee, 18 TombstoneMarket | — | DEX-admin / lifecycle-gated |
| 2 CreateMarket, 3 UpdateMarketAuth | — | marketAdmin-signed |
| **4 UpdateOracle** | — | **oracleAuth-signed — the only writer of mark, K, premiumEwma, funding** |
| 5 InitPortfolio, 6 Deposit, 7 Withdraw, 9 WithdrawInsurance, 19 CloseAccount, 22 SetPortfolioMatcher | — | owner/receipt-owner-signed, self-only |
| 8 DepositInsurance | anyone | own funds in; receipt-bound out |
| 11 Trade | both owners | bilateral, consenting |
| 21 ClaimReward | rewm PDA only | reachable solely via reward-program CPI |
| 20 SweepSurplus | DEX-admin-signed | pays pinned feeVault; live S = 0 |
| **10 RefreshLeg** | **permissionless** | see below |
| **12 Liquidate** | **permissionless** | see below |
| **13 ClearDeadLeg** | **permissionless** | dead legs only |
| **14 StartWindDown** | permissionless **iff oracle age > 9000** | gate is keeper silence |
| **15 ForceClosePair** | signerless, wind-down + exitWindow only | pays leg owners |
| 16 ResolveMarket / 17 ClaimResolved | wind-down + zero-OI preconditions | unreachable live |

Reward ops 1/3 (Start/Settle) and adapter op 1 (Crank) are permissionless and
covered in Item 1 / DEEPDIVE3 W2 (adapter crank is fully account-pinned and its
CPI fails core's `oracleAuth` check for this market).

**What the permissionless cranks can and cannot do:**
- **RefreshLeg** settles a leg against the *existing* K accumulators and realizes
  PnL under the standard rules — value lands in the **leg owner's** capital,
  bounded by realizedPool/pro-rata accounting. It takes no price/funding inputs,
  deliberately skips the freshness check (a frozen mark ⇒ `dK = 0` ⇒ it settles
  zero new PnL), and its only other mode (`probeBankrupt`) stamps a flag on legs
  that are *already* genuinely bankrupt (`loss > posPnl + capital + lockedMm`),
  mutating no balances. Calling it on a victim's leg pays the victim, early.
- **Liquidate** acts only on legs failing margin/bankruptcy checks; every mode
  reverts on a healthy leg, and any liquidator compensation comes out of the
  distressed leg's own collateral under the margin rules. Both seeded legs and
  the LP are healthy; there is no victim. Spamming it reverts; withholding it
  changes nothing — no state drifts in a withholder's favor, because funding and
  PnL move only inside keeper-signed UpdateOracle.
- **ClearDeadLeg** touches only legs with `rawBasis == 0` (or cleared-bankrupt
  residuals) and routes value per the same accounting (DEEPDIVE2 §2). Live legs
  are not dead.
- **StartWindDown / ForceClosePair** are the known contingent pair (BLOCKED on
  ~60 min of keeper silence; pays owners, never callers — DEEPDIVE2 §2).

**Delay / front-run / sandwich analysis:**
- *Delay the keeper:* no on-chain lever exists. UpdateOracle needs only the
  keeper's signature and one writable market account; nothing an attacker can
  spam locks the keeper out (write-lock contention is generic leader scheduling,
  not a protocol path, and the staleness budget is 9,000 slots ≈ 60 min against
  a 2 s poll + 5 min backup — ~30× headroom). Making the market stale also
  blocks the *attacker's own* opens (`checkOracleFresh`), so staleness is
  self-harming, not extractive.
- *Front-run / sandwich a push:* the matcher reads the mark in the same
  transaction that fills (DEEPDIVE3 W4 — no stale-quote window). A fill before
  the push uses the old mark; after, the new one. That is precisely the standing
  stale-mark line, already priced (breakeven 43–45 bps; the post-push ramp pause
  then shuts fills for 150 slots). No crank amplifies it.
- *Skew the mark:* would require the keeper's key or moving spot on two major
  venues — off-chain trust assumptions, not an on-chain surface.

**Item 2 verdict: DEAD.** Gates, named: `handleUpdateOracle`'s
`requireSigner oracleAuth` + `requireKeyEq(oracleAuth, mkt.oracleAuth)`; the
per-slot step limit (`curSlot > lastOracleSlot`) and `maxMoveBps` clamp; the
ramp stamp's confinement to keeper pushes and genuine shortfall settlements;
`handleTrade`'s dual-owner signatures; and the crank set's structural property
that every permissionless handler settles *existing* accounting to its *owner*
and none accepts a price, funding, or destination input from the caller.

---

## Bottom line

Both peripheral surfaces are **DEAD** on the live build. The reward module's one
real flaw — a ~14× underpriced virtual reserve for wSOL — is sealed behind an
unfundable $1.00 epoch gate (≈ −$8.59 to self-fund the current $0.83 gap) and
self-corrects after a single healthy epoch; it warrants a watcher note on
`rewardAccrued ≥ 1,000,000`, nothing more. The mark's trust chain has exactly
one signer and no permissionless crank anywhere in the three programs writes
price, funding, or a ramp stamp. What remains live is unchanged: the stale-mark
weather line and the keeper-silence wind-down contingency, both already stood up
in the sentinel.

*Sources: `lean-src/Percolator/RewardModule.lean` (full handler read),
`lean-src/Percolator/Program.lean` (UpdateOracle, RefreshLeg, Trade, Liquidate,
creditTradeFee, settleAndRefreshLeg, dispatch), live cfg/fork decode from
`deepdive3/fork_state.tsv` (slot 475,121,635), DEEPDIVE2 §§2–5, DEEPDIVE3 W2/W4.*
