# WAVE 2 — Percolator Round 4, second hunt wave (fork-only)

**No candidate. Nothing in this wave is claimable, and no repro is staged for the
mainnet-parameter gate, because no angle produced an extraction.**

Fork state: mainnet slot **475,197,563** (fetched read-only via the Helius helper;
`wave2/fork_state.tsv`, 62 accounts, all six markets + both insurance receipts
enumerated via `getProgramAccounts`). Pins re-verified at that slot: core PD
475,128,896 sha `99de7e3e…` (build #4, lean 3faf5b3), new matcher PD 475,144,491
(account-data hash matches MATCHER-V2's `c5b08f36…` ELF-area value; executed ELF
24,401 B zero-trimmed, same bytes MATCHER-FUZZ ran), feed PD 475,130,703 sha
`58a6e753…`, old matcher / reward / adapter full-account hashes unchanged.
DEX identity exact at the fork slot: vault SPL 513,967,437 == vaultBalance ==
C 343,893,270 + I 168,302,088 + R 1,453,722 + S 0 + Rew 318,357.

Rules honored: LiteSVM fork only, landed ELFs, zero mainnet transactions, zero
signatures from the percolator-r4 wallets, no sentinel/watcher/cron touched.

| # | Angle | Verdict |
|---|-------|---------|
| 1 | Insurance share-accounting fuzz (build #4) | **DEAD** — 40,000 sequences clean |
| 2 | Wind-down end-to-end on build #4 | **DEAD** — escrow corner executed on both builds; payouts fair |
| 3 | Feed program byte-read | **DEAD** — keeper-only writes; no third-party influence path |
| 4 | The +26,088 DEX residual | **RESOLVED (not a residual)** — orphan insurance on markets 3/4/5; admin-only sweep |
| 5 | Market 1 vs 6 core parameter asymmetry | **DEAD** — parameters byte-identical; isolation verified on fork |

Harness: `wave2/src/main.rs` (extends the MATCHER-FUZZ crate), modes `insfuzz`,
`instarget`, `winddown`, `wdd`, `whale`, `feedtest`, `xmarket`. Logs alongside.

---

## Angle 1 — Insurance share accounting: DEAD

The C-1 family (share forgery / NAV manipulation) against build #4's rewritten
`handleDepositInsurance` / `handleWithdrawInsurance`, on the *live* state — which
turns out to include the two hardest starting configurations for free: markets 1
and 6 at par (84,138,000 ins == 84,138,000 shares, authority-held, live OI), and
**markets 3/4/5 holding orphan insurance with zero shares outstanding**
(7,114 / 7,116 / 11,858), plus virgin market 2 (0 / 0).

**Stateful fuzz** (`insfuzz`, seeds `0xCE11` + `0xBEEF`): 5 actors × 6 markets,
6–20 ops per sequence (deposits 55% — 12% of them donations — warps 30%,
withdraws 15%), rounding-hostile amounts (1–13 atoms, primes 97 / 999,983,
999,999 / 1,000,000 / 1,000,001, 2^20, 10^7, 84,138,000, 10^9, u64::MAX), then
a full-exit phase (warp +400, burn every share) at the end of every sequence.
Oracles after **every op**: the DEX identity
`SPL == vaultBalance == C+I+R+S+Rew` and the structural gaps
(Σ market insurance == totalInsurance, Σ realizedPool == totalResidual, both 0
at this slot); per-sequence per-market pool conservation
(`ins₀ + deposits + donations == ins_final + payouts`, exact); collective
extraction check against the pre-existing non-actor claim.

- **40,000 sequences, 206,847 successful deposits, 159,754 successful
  withdraws** (≈106k further ops reverted on the designed gates).
- **0 conservation breaks, 0 pool breaks, 0 extraction flags.**
- **Max collective actor net over all 40,000 sequences: 0 atoms.** No sequence
  ended positive at all — floors favor the pool everywhere.

**Deterministic edges** (`instarget`, `whale`):

- **IT1 — first-depositor lock (market 3, orphan 7,114):** deposit of 999,999
  reverts (103, below MIN_FIRST); 1,000,000 mints exactly 1,000,000 shares,
  totalInsShares becomes 1,007,114 (7,114 dead shares minted to nobody);
  withdraw-all returns exactly 1,000,000; the 7,114 stays stranded behind dead
  shares. The orphan pool is not a prize.
- **IT2 — virgin market 2:** clean 1:1 round trip, pool returns to 0/0.
- **IT3 — donation inflation (ERC-4626 style):** attacker deposits 1,000,000,
  donates 100,000,000; victim deposits 1,000,000 → 9,900 shares → payout
  999,900. Attacker exits with 101,000,100. Sum out == sum in (102,000,000):
  strictly zero-sum — the attacker's +100 is the victim's rounding loss,
  requires a voluntary later victim, and touches no pre-existing value.
- **IT4 — cooldown:** on live-OI market 1, withdraw at bucket-diff 9 reverts
  (118 nonzeroOi), diff 10 succeeds, payout exact. A 1-atom re-deposit resets
  the receipt bucket and re-locks the full balance (IT4b).
- **IT5/WHALE — u64 edges:** u64::MAX / 2^62 deposits against a 10^13 balance
  revert at the SPL transfer (108); with a 2^63 balance, a 2^62 deposit into
  virgin market 2 mints exactly 2^62 shares and withdraws exactly 2^62 back;
  into orphan market 3 it mints 2^62 shares against 2^62 + 7,114 total and
  still withdraws exactly 2^62 — the dead-share lock is scale-invariant. A
  1-atom deposit after the whale mints exactly 1 share (NAV/share == 1).
- **IT7 — the one real code asymmetry, live-unreachable:** with `insFronted`
  patched to 500,000 by state surgery, a deposit into *empty* market 3
  succeeds priced on `ins` alone (the empty-market branch skips the fronted
  check); the same surgery on non-empty market 1 reverts (119 nonzeroState).
  Reachability: `insFronted` is created only by `realizeFrontedPnl`, which
  requires `maxFrontBps > 0`; **maxFrontBps = 0 on all six live markets**, so
  `insFronted ≡ 0` on mainnet and the pricing gap has no live input.

## Angle 2 — Wind-down end-to-end on build #4: DEAD

**WD-A — market 6's live escrow state, played to the end.** At the fork slot
market 6 sits at R 79,076 < T 258,486, deficitMode 0 — winners cannot be paid
in full from the pool as-is. Permissionless settles: refreshing the loser
(counterparty, long 100,000) debits its latent loss into R (R → 371,900 ≥
T 371,897), fully backing every stored claim. Third party starts wind-down
after a 9,001-slot warp; ForceClosePair inside the exit window reverts 117
(exitWindowActive); at +11 it settles and closes both legs (raw 100,000 →
0/0), leaving R 79,078 against T 79,075 — the one claim belonging to a
portfolio outside the fetched set, fully backed, 3 atoms of rounding dust
over. Caller gain: 0. Every value movement was a leg owner's own claim at
the frozen mark.

**WD-B — engineered deficit on market 1.** Bilateral 0.004 BTC pair (W long /
L short), mark pushed +30% through the program's own clamp via patched
oracleAuth, L liquidated permissionlessly: L equity → 0, R 1,374,644 →
31,327,196 (L's capped debit), **deficitMode latches 1**, shortfall written
off. W's claim (71,171,160) escrows on refresh while its leg is open; W is
force-closed flat against the live shorts; with its leg closed and others
open, force-refresh still pays **0** (deficit-branch escrow). Conservation
exact at every checkpoint; the liquidator/caller extracted nothing beyond
the designed (here zero, bankrupt) liquidation fee.
*Observation (liveness, not value):* after ADL reductions, some legs end with
rawBasis > 0 but effective quantity 0; ForceClosePair reduces by
min(effective…) = 0 for them, so a fully-ADL'd market cannot be flattened by
third parties alone — ResolveMarket (118 nonzeroOi) then waits on the leg
owners' own refreshes/closes. No value is movable by this; it only delays
resolution.

**WD-D — the fn@828 discriminator, executed (the wave's sharpest test).**
REPIN4 derived that build #4 changed `realizeWinnerPnl` so a *closed* winning
leg escrows while any rawBasis remains open; build #3 paid it pro-rata
immediately under `force`. Executed identically on both ELFs against market
6's live R<T / deficit-free state: small pair opened, mark +30%, closed
bilaterally → winner holds a closed leg with stored claim 4,932,102
(R 5,011,179 < T 5,190,588, deficitMode 0, cross/counter legs still open).
Force-refresh:

- **Build #4 (landed): paid = 0.** Claim retained in full.
- **Build #3: paid = 4,761,627** — exactly ⌊4,932,102 × 5,011,179 / 5,190,588⌋,
  leg consumed, R → 249,552.

The #4 fix is real and load-bearing. Note the #3 behavior was itself
pro-rata *fair* (a queue-ordering unfairness toward still-open legs, not an
over-extraction) — and it no longer exists on mainnet.

**WD-C — late-joiner battery (market 1 in wind-down):** InitPortfolio +
DepositCollateral succeed (portfolio-level, no market gate — by design);
bilateral Trade open reverts 101 (invalidStatus); DepositInsurance succeeds
(the quantified capture from doing so is the resolve-dust test below: 0
atoms); ResolveMarket with OI reverts 118; ClaimResolved on an unresolved
market reverts 101; withdrawing against the *authority's* receipt with a
forged signer reverts 111 (ownerMismatch).

**Resolve-dust capture, quantified (IT6):** start wind-down on orphan market
3 (anyone can — its oracle is ~118k slots stale), deposit 10,000,000 during
wind-down (99.93% of shares), resolve: the market's 1-atom realizedPool dust
sweeps into insurance (10,007,114 → 10,007,115); withdraw-all pays exactly
10,000,000. **Dust captured: 0 atoms.** Without a deposit, resolve sweeps the
orphan 11,858 + 1 dust of market 5 into totalSurplus (+11,859 measured) —
payable only by the admin-signed SweepSurplus to the pinned feeVault.

## Angle 3 — Feed program byte-read: DEAD

Program `GAtaoDQ8…`, ELF 19,824 B, sha `58a6e753…` (PD slot 475,130,703).

- **Source** (organizers' cli repo, `lean-devnet/mock-feed/src/lib.rs`, 28
  lines) matches the landed hash recorded in the cli: a single implicit
  instruction — accounts [feed (writable), authority (signer)]; writes up to
  32 instruction bytes verbatim at `feed[0..n]`; bytes 32..64 hold the
  authority, claimed by the first write if zero, else the signer must equal
  it. No discriminator, no other instruction.
- **Syscall surface (relocation audit of the whole ELF):** the binary
  references exactly `sol_memcpy_` ×1, `sol_log_` ×2 (panic path), `abort`
  ×3. **No invoke/CPI, no sysvar/clock reads, no program-address creation,
  no account creation/close.** The program cannot move value, cannot read
  time, cannot call the core or matcher.
- **Empirical suite** (`feedtest`, on fork-owned accounts): claim + write by
  A ✓ verbatim; write by non-authority B ✗ IllegalOwner; 33-byte data ✗
  InvalidInstructionData; **partial-overwrite quirk:** an 8-byte write
  replaces only bytes 0..8, leaving price/conf/publishSlot from the previous
  write (authority-only, and the keeper's real writes are full 32-byte
  atomic mark+feed updates); authority passed as non-signer ✗
  MissingRequiredSignature (program-side check); feed account owned by
  another program ✗ IllegalOwner; a zero-byte write still claims authority
  on a fresh account (harmless — see below); a rogue feed account claimed by
  the attacker with a 2× price is rejected by TradeWithMatcher with 302
  (feedMismatch) because the matcher ctx pins the two real feed keys, while
  the pinned feed fills normally.
- **Mainnet enumeration:** the feed program owns **exactly 2 accounts** —
  the BTC and ETH feeds, both keeper-claimed, both fresh at read time
  (publish slots 475,201,266 / 475,201,290). There is no unclaimed feed
  account, and creating a new one buys nothing (ctx pinning).

The only write path is the keeper keypair `GidoyxeA…`, which is also
oracleAuth and feed authority by design. Nothing a third party can do
influences the values the matcher trusts.

## Angle 4 — The +26,088 "residual": RESOLVED

It was never unaccounted. At slot 475,197,563:

| market | insurance | totalInsShares |
|--------|-----------|----------------|
| 1 (BTC) | 84,138,000 | 84,138,000 |
| 2 | 0 | 0 |
| 3 | **7,114** | **0** |
| 4 | **7,116** | **0** |
| 5 | **11,858** | **0** |
| 6 (ETH) | 84,138,000 | 84,138,000 |
| **Σ** | **168,302,088** | |

Σ market insurance == DEX totalInsurance **exactly** (gap 0), Σ realizedPool
1,453,722 == totalResidual exactly, Σ rewardAccrued 318,357 == totalRewards
exactly. The "+26,088" is the sum 7,114 + 7,116 + 11,858 of **orphan
insurance on dormant sibling markets 3/4/5** — genesis-era insurance deposits
whose receipts no longer exist (shares are 0). The "residual" framing came
from decomposing the vault against markets 1+6 only. The figure has been
constant since at least slot 475,116,109.

**Claimability: none for any non-admin.**
- WithdrawInsurance needs a receipt with shares; none exist on 3/4/5, and a
  first deposit mints dead shares that lock the orphan permanently (IT1,
  WHALE — verified at 1,000,000 and at 2^62).
- The only exit is ResolveMarket → `sweepResolvedDust` → totalSurplus →
  SweepSurplus, which requires the **DEX admin's** signature and pays the
  pinned feeVault (IT6b measured the sweep: +11,859 on market 5).
- Anyone *can* force markets 2–5 into wind-down today (their oracles are
  112k–122k slots stale vs the 9,000 gate) and resolve them — a state
  transition with zero value to the caller; the funds land in the admin's
  surplus bucket, not the caller's.
- **Growth:** no reachable op grows it. Trade fees route to insurance only
  when fundingCfg == 0; all six markets carry fundingCfg 405324395992842340
  (≠ 0), so fees go to surplus/rewards. Insurance on 3/4/5 can grow only via
  voluntary deposits/donations.

Sibling-market context: markets 2–5 share every parameter with 1/6 except
rewardBps = 0 (recipient = zero address) and a different marketAdmin
(`7vMP8KnM…`, not the DEX admin) with per-market oracleAuth keys that have
never written (marks are genesis values). They are inert.

## Angle 5 — Market 1 vs market 6 core asymmetry: DEAD

Field-by-field diff of the live 416-byte market accounts (slot 475,197,563):
**every parameter is identical** — status, deficitMode, maxFrontBps 0,
exitWindow 10, maxStaleness 9,000, imBps 1,000, mmBps 600, liqFeeBps 50,
tradeFeeBps 2, maxMoveBps 100, maxInsDrawBps 2,500, maxOi 10^12, insurance
seed 84,138,000, totalInsShares 84,138,000, ADL 1,000,000,000/1,000,000,000,
minMm 0, rewardBps 10,000, **fundingCfg packed word 405324395992842340
(baseIntE6 100, deadbandE6 500, maxFund8hBps 100, decaySlots 1440),
premiumEwma neutral**, same DEX, same oracleAuth (keeper), same marketAdmin.
Differences are only asset price, oracle recency, live flow state (R, T, OI,
activeLegs, accrued rewards), and the reward recipient — each market's own
reward-module PDA, by construction. The two reward cfg accounts are
byte-identical across their entire scalar region; differences are confined
to embedded pubkeys and a +2^32 counter word (an index, not a parameter).

Fork confirmations (`xmarket`):
- **X1 — per-market isolation in one portfolio:** the counterparty portfolio
  (winning mkt1 leg, latent-loser mkt6 leg) realizes its market-1 claim in
  full (+1,304,081 to capital at current K) while market 6 sits R<T; the
  cross portfolio's market-6 claim stays unrealized under the same program
  state. Deficit/escrow state never crosses markets.
- **X2 — withdraw freshness is per-leg, not per-market-panic:** withdrawing
  with open legs requires same-slot refreshes and the leg markets passed as
  trailing accounts; a *stale* oracle on one leg's market does **not** block
  withdrawal while its mark (hence K) is unmoved.
- **X3 — the guarded case is the same-slot one:** refresh leg → oracle moves
  +0.3% in the same slot → withdraw reverts 122 (stalePortfolioLeg); refresh
  again → withdraw succeeds. The anti-staleness defense works exactly where
  it is aimed.

Fee-treatment check across all six markets: siblings (rewardBps 0) route
fees 0% rewards / remainder to surplus — the same code path as 1/6 minus the
reward share; no market routes fees to insurance (fundingCfg ≠ 0
everywhere), so the cross-market fee-wash into one's own insurance shares
does not exist at the core level either.

---

## Coverage limits (honest)

- One fork slot (475,197,563); live flow since then is not reflected. Pins
  were re-verified at fetch time; a program upgrade mid-wave would not be
  seen here (the sentinel's job, untouched).
- The keeper keypair and the prize portfolios' owners are not available in
  fork: feed writes were tested on attacker-owned feed accounts (the
  program's checks are account-local, so this is equivalent), and prize-leg
  value was measured via permissionless refresh/ForceClosePair + equity
  reads rather than owner withdrawals.
- Insurance-fuzz NAV movers were deposits/donations/withdrawals — the only
  insurance movers reachable on live parameters (trade fees and loser
  debits never touch insurance when fundingCfg ≠ 0; fronting is disabled).
- WD-B's market did not reach ResolveMarket (ADL zombie legs, above);
  the resolve path itself is executed on markets 3, 5 (IT6/IT6b), 6 (WD-A
  endgame state), and in prior waves on market 1.
- Amounts above 2^62 were tested only in the whale mode (single-actor);
  the fuzz caps per-op amounts at 10^9 against 10^13 balances.

## Bottom line

Wave 2 closes the last unexecuted surfaces: insurance share accounting is
clean under 40,000 stateful sequences plus every deterministic edge
(first-depositor lock, donation inflation, cooldown boundary, whale
amounts); the build-#4 escrow fix is executed-proven against build #3
(0 paid vs 4,761,627 pro-rata on identical state — and even #3 was fair,
not extractive); the feed program has no third-party write path at all;
the +26,088 is orphaned genesis insurance on dormant markets, sweepable
only by the DEX admin; markets 1 and 6 are parameter-identical. Combined
with all prior waves, no reachable path on the landed builds extracts more
than a participant puts in. The remaining live lines are unchanged and
weather-only: a >9,000-slot keeper outage opening the wind-down gate, and
the ~60-second frozen-feed residual under the 150-slot feed-age cap.
