# VERIFY10 — Round 9 re-pin, conservation & differential keeper-walk (747e2c9 / lean-mainnet-v6.json)

Read-only verification. No mainnet transaction, no signing. Everything below is
reproduced from on-chain bytes and the deployed ELFs; nothing is taken from the
manifest's claims without checking it against chain.

## 0. How Round 9 was detected

Round 9 was not announced to this session — it was caught on-chain. While
re-extracting the Round-8 ELFs, all six ProgramData accounts showed a new,
tightly-clustered deploy slot (~`479651xxx`, within ~40 slots of each other) and
no longer hashed to the Round-8 manifest. `percolator-cli` `origin/master` had
moved to `747c4fb "Round 9 live on mainnet: lean-mainnet-v6.json"`. Round 8
(`2bb0aa2` / v5) is superseded.

- **Round 9 commit:** `747e2c9`  **manifest:** `lean-mainnet-v6.json`
- **migratedFrom:** round 8 `2bb0aa2` at `2026-12-10T03:39:34Z`;
  `round9CompleteAt 03:40:04Z`, `verifiedAt 03:40:19Z`.
- **lowering toolchain:** `lean-svm 8183dbd` (was `9d24df9` in R8) — a new
  compiler, which is the main reason the differential harness (below) is worth
  re-running even where the source logic looks unchanged.

## 1. Re-pin — 6/6 programs byte-exact to v6

For each program: read the program account (jsonParsed → `programData`), read the
ProgramData account raw, take `elf = data[45 : 45+len]`, compute `sha256`, require
the remainder `data[45+len:]` all-zero, and read `last_deployed_slot@4` and
`authority@13`.

| program | id | len | sha256 ✓ | rem-zero | deploy slot |
|---|---|---|---|---|---|
| percolator (core) | `HYFrkped…` | 91176 | ✓ | ✓ | 479651227 |
| oracle_adapter | `DDBZLhYy…` | 23904 | ✓ | ✓ | 479651265 |
| reward_module | `FZvzefaX…` | 27520 | ✓ | ✓ | 479651298 |
| insurance_module | `8sBbYVTL…` | 22800 | ✓ | ✓ | 479651331 |
| oracle_amm_matcher | `C1sXGX9u…` | 30256 | ✓ | ✓ | 479651419 |
| percolator_vault | `Cq38kesd…` | 40936 | ✓ | ✓ | 479651383 |

All six upgrade authorities = the funder key
`A3Mu2nQdjJXhJkuUDBbF2BdvgDs5KodNE9XsetXNMrCK` (**unburned** — this is the
redeploy mechanism that rolls the rounds, not a finding). Every program grew vs
Round 8 (core +4232 B, insurance +3680, matcher +4344, vault +9688), i.e. Round
9 is a real new build, not a re-pin of the same bytes.

## 2. Conservation — V == SPL == C+I+R+F+B, exact

The Dex collateral vault is read from the Dex account itself (`dex[40:72]` =
`GEDzjc5ykyYkR5G3jVEFpkxV8o64UJ7EF7CE9Goi5Vdg`), **not** from the manifest
`quoteVault` field (`9GASui…`), which is a reward escrow (owner = a market
`rewAuth`), balance unrelated to `V`. This matters: taking the manifest field at
face value would have shown a spurious `V ≠ SPL`.

At slot `479670769`:

```
V  @88 = 6962465424
C  @96 = 4192372592
I @104 = 1380170148
R @112 = 477498
F @120 = 9285186
B @128 = 1380160000
C+I+R+F+B = 6962465424      V==sum   diff 0
SPL(GEDz) = 6962465424      V==SPL   diff 0      V<=SPL  true
```

Both markets ACTIVE, `insFronted = 0`, `insurance == buffer == 690,080,000` per
market, balanced open interest (oiLong == oiShort). Matches the manifest smoke
(`V = 6962465424 @479654577`) to the atom.

## 3. What changed in Round 9 (runtime surface, not proofs)

Excluding `Verify/` (proof refactors, −2,678 LoC of compression), the runtime
diff `2bb0aa2 → 747e2c9` is concentrated in:
`PercolatorVault.lean (+355)`, `InsuranceModule.lean (+234)`,
`OracleAmmMatcher.lean (+195)`, `RewardModule.lean (+105)`,
`OracleAdapter.lean (+38)`, with smaller touches to `Core/{Kernels,TradeAndLiqOps}`.

The theme is **generalization + hardening**, and the new economic primitives are
structured so a withdrawer can never be paid more than their fair realized share:

- **Insurance module now also manages the buffer bucket** (`poolKind` 0 =
  insurance via Core Op 8/9, 1 = buffer via new Core Op 24/25, seed `buf_pool`).
  The live Round-9 markets use `bufferAuthMode: module` — so **both** `I` and `B`
  (the two funder-backed buckets) now sit behind the same LP-share model the
  prior rounds proved: dead shares (`1000`), cash-only withdraw
  `floor(shares·bucket/totalShares) ≤ bucket`, zero-dilution deposits, and
  "staying-LP cash-per-share non-decreasing". A reincarnation guard binds the
  pool to `mkt.marketId` so a resolved+recreated market at the same pubkey can't
  inherit an old pool PDA.
- **Vault + insurance queued withdrawal with an exit cap.** `RequestWithdraw`
  snapshots `exitCapPayout = floor(req·totCap/totSh)` at fresh NAV and stops the
  queued shares earning reward-slots; `Withdraw` then pays
  `min(livePayout, floor(burn·exitCapPayout/pending))`. Upside is capped at
  request time, downside still flows through `livePayout` — so payout is still
  `≤ livePayout = floor(burn·totCap/totSh) ≤ fair share` (Thm `pv_withdraw_le_capital`).
- **Vault hardening:** same-slot deposit→withdraw forbidden while a position is
  open (Issue #52 #1); post-withdraw `totalIm ≤ equity/5` (#52 #2); takeover now
  requires the *realized* keeper fee to cover `ceil(takenQty·gap/POS_SCALE)` with
  the feed-confidence folded into `gap` (Grok R22 / #56); AMM must quote **this**
  vault's own portfolio (PR #51); fee token may carry no SPL delegate /
  close-authority (#50).

Every new leg of the freshness gate from Round 8 is retained: before any
mint/burn, each open leg must be the real Market account (key-matched), refreshed
in `curSlot`, post-oracle, `entryK == kSide`, `cachedMm == live-recompute`, and
non-bankrupt. The proof hypotheses (realized `totCap`, `Σ posPnl == 0` on
deposit) are enforced on-chain. **No new extraction vector was introduced at the
source level; several were closed.**

The one class the source review *cannot* close is a **Lean→sBPF lowering gap**:
the in-file proofs are at the source level, so a miscompile that breaks
conservation would pass every proof yet be directly capturable on-chain. Round 9
pins a new lowering toolchain, so that class is live — which is what §4 tests.

## 4. Differential keeper-walk on the deployed bytes

`reports/r9-keeper-walk/` loads the six deployed ELFs into `litesvm` over the
live snapshot and drives the two permissionless keeper ops (oracle crank +
RefreshLeg) while crashing one feed and pumping the other, asserting
`V == C+I+R+F+B` and `V ≤ T_actual` every step.

| run | move | steps | worst \|V−sum\| | V≤T | buffer | outcome |
|---|---|---|---|---|---|---|
| crashBTC-pumpETH | BTC −40% / ETH +60% | 3000 | **0** | ✓ | untouched | fronting ramps to cap, 107 thereafter |
| pumpBTC-crashETH | BTC +60% / ETH −40% | 3000 | **0** | ✓ | untouched | symmetric |

The adverse run drives the ~19×-leveraged cross deeply underwater. The **new
fronting path activates correctly**: `insF` ramps to the immutable `maxFrontBps`
cap (BTC ≈ 343.9M, ETH ≈ 344.8M), `I` drains `1,380.17M → 691.49M`, the
counterparty gain settles into `C`, and the buffer `B` is never touched. Once a
leg crosses `bankruptMark`, RefreshLeg returns error 107 (`insufficientMargin`)
— the permissionless path refusing to over-settle, exactly as in Round 7. **The
5-bucket identity never left zero on the deployed Round-9 bytes.**

## 5. Verdict & honest scope

- Re-pin ✓ (6/6 byte-exact to v6), conservation ✓ (exact), surface map ✓ (all
  new mechanics are defensive; proof hypotheses enforced), differential walk ✓
  (conservation held under ±shock on the deployed bytes, both directions).
- **No capture found on the surfaces exercised.** This is a verification result,
  not a proof of total safety.
- **Not yet driven in the harness:** the newly-lowered **LP-share module ops**
  themselves — insurance/buffer `Deposit → RequestWithdraw → Withdraw/Cancel` and
  vault `DepositVault → RequestWithdrawVault → WithdrawVault`, with a funded test
  depositor — are the obvious next differential target, since they are the paths
  most changed this round and the ones that touch `I`/`B`/vault capital directly.
  The keeper-walk here exercises the core settlement around them, not the
  deposit/withdraw accounting itself.

No fund movement is proposed or performed; a live break, if one were ever found,
would require a specific costed plan and the operator's own signature at
execution time.
