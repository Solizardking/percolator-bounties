# VERIFY9 — Round 7 (c1edaff) dynamic verification: deployed bytes + LiteSVM keeper-walk

Date: 2026-12-09. Companion to [`../FINDINGS-R7-REDEPLOY.md`](../FINDINGS-R7-REDEPLOY.md)
(REPIN9, the on-chain byte verification) and to the `8dc1bbe`-line
[`REPIN8-R7.md`](REPIN8-R7.md) / [`VERIFY8-R7.md`](VERIFY8-R7.md).

Goal: two author-trust-free checks against the **live c1edaff deployment** —
(A) re-confirm the deployed bytes equal the published manifest, by a second
method (ProgramData extract → sha256); and (B) a **dynamic differential
rehearsal** — load the deployed ELF bytes + live account state into a real
Agave-family runtime (LiteSVM) and drive the permissionless keeper ops,
asserting the conservation invariant at every step. This also closes the one
item REPIN9 §2 left open: *conservation on the c1edaff state was not recomputed
there.* It now is — exact.

Read-only throughout: no keys, no mainnet transactions, nothing signed. The VM
is a local sandbox; no state here touches mainnet.

**Scope honesty (what this is NOT):** VERIFY9 does **not** re-run the VERIFY8
pipeline for c1edaff — it does not recompile the Lean source through `--certify`
to reproduce the hashes from source, and it does not re-elaborate c1edaff's
`+319` new theorems (0-`sorry` / axiom re-check). Those remain trusted to the
author's published proof build until a VERIFY8-parity pass is run on c1edaff
(see §D, open follow-up). The byte check here is extract-and-hash against the
manifest, not a from-source reproduction. The keeper-walk is a complementary,
dynamic check, not a substitute for the proofs.

---

## A. Byte re-confirmation — on-chain ELF == c1edaff manifest (second method)

Extracted each program's live ELF from its ProgramData account
(`ProgramData[45 : 45+len]`, remainder all-zero) and `sha256sum`'d it, then
compared to `lean-mainnet-v4.json` at cli `2656166f` (`commit: c1edaff`). This
reproduces REPIN9 §1's verdict by an independent local hash of the raw bytes.

| program | len (manifest == extract) | sha256 (manifest == on-chain extract) |
|---|---:|---|
| percolator (core) | 86944 | `723105606b8e60285ef1186a20ac4f02583e14515cb58e329aac29d2a3bdc650` ✅ |
| oracle_adapter | 22224 | `2b94c0adf61de778e4ed596f401df5a9d114329bdf39da2dac293a87ae32d5a0` ✅ |
| reward_module | 24040 | `f30c0f6695b210072bee05fcb94ff51664050398f6318da6f2df913c403e9608` ✅ |
| insurance_module | 16264 | `59514756634c1b57434ef37ad046a23384f8551620fab38274538d8ebc533667` ✅ |
| oracle_amm_matcher | 25912 | `f162e6926b2292fb54dfb71eb0fefe31c7d2f413ff7f4d74b4ab65ad7ab3156f` ✅ |

All five byte-for-byte. Upgrade authority unmoved (funder `A3Mu…MrCK`,
unburned). Core shrank 97416→86944 B, consistent with the Typed-DSL rewrite
retiring the legacy proof-carrying path; the other four grew slightly.

**Manifest bookkeeping note (not a capture):** the JSON's
`/ammVault/matcherSha256` still lists the *old* 8dc1bbe matcher hash
`1fb047e9…` (25656 B), while `/programs/oracle_amm_matcher` is the new
`f162e6…` (25912 B) — and the new hash is what is actually deployed on-chain.
This looks like a stale display field the redeploy did not bump; the live
binding is the program **id** `C1sXGX9…` + the on-chain OracleAmm ctx, not that
JSON string. If any consumer hard-checks `matcherSha256 == 1fb047e9`, the only
consequence is a liveness/DoS (glory channel, $0), never an accounting break.
Flagged for the author; no money path.

---

## B. LiteSVM differential keeper-walk (the phase-2 rehearsal)

**Harness:** [`r7-keeper-walk/`](r7-keeper-walk/) — `litesvm 0.18.x` (real Agave
runtime family; sBPF v3), the five deployed ELFs loaded with `add_program`, and
a **111-account live snapshot** imported with `set_account`: dex, both markets
(id 7/8), both insurance pools, both Pyth feeds, the SPL vault, the live cross
portfolio `BeHkvUQN…`, the LP counterparty `ConjRXr…`, plus the full
`getProgramAccounts` set for all five programs.

**Driven ops — the only two permissionless keeper entrypoints:**
- **oracle crank** (`oracle_adapter` op 1): feed pinned to a target, `postedSlot`
  / `publishTime` kept fresh each slot so freshness passes; the core clamps the
  mark toward target at the full `maxMoveBps` (~5 bps) per step.
- **RefreshLeg** (core op 10, `optFlag 0` = permissionless): the cross and LP
  legs on both markets, every step.

**Walk:** clock started strictly above both markets' `lastOracleSlot` (core
guards `curSlot > lastOracleSlot`, err 126 `oracleSameSlot`), stepped +2 slots
(never consecutive → no half-step clamp), 1200 steps per direction, until each
mark reached its clamp target:
1. **Adverse-to-cross:** BTC −40%, ETH +60% (cross is long-BTC / short-ETH → both
   legs underwater; this is the bad-debt / insurance-fronting / buffer path).
2. **Favorable-to-cross:** BTC +60%, ETH −40% (drives the LP counterparty's side).

**Invariant asserted every step:** `V(@88) == C(@96)+I(@104)+R(@112)+F(@120)+B(@128)`,
each bucket ≥ 0, and `V ≤ T_actual` (real SPL vault amount @64). Stop + dump on
any violation.

### Result — conservation never broke; nothing extractable

| bucket | start | adverse end | favorable end |
|---|---:|---:|---:|
| V (vault header) | 6,990,421,267 | 6,990,421,267 | 6,990,421,267 |
| T_actual (SPL vault) | 6,990,421,267 | 6,990,421,267 | 6,990,421,267 |
| C totalCapital | 4,205,659,303 | 4,904,928,318 | 4,107,404,752 |
| I totalInsurance | 1,386,846,148 | 694,813,278 | 1,386,846,148 |
| R totalResidual | 7,236,162 | 17 | 105,490,713 |
| F totalRewards | 3,839,654 | 3,839,654 | 3,839,654 |
| B totalBuffer | 1,386,840,000 | **1,386,840,000** | **1,386,840,000** |

`worst |V − (C+I+R+F+B)| over all 2400 steps = 0`. `V ≤ T_actual` held
throughout; V and the real SPL vault balance never moved. **This closes
REPIN9 §2: conservation holds exactly on the live c1edaff state, and stays
exact under a ±40–60% adverse mark walk driven by the permissionless ops.**

### Why it holds (designed bounds, exercised)
- **Adverse:** losses settled into insurance fronting (I: 1.387B→695M; each
  market's `insFronted` rose to ~346M) until fronting hit the **immutable
  per-market `maxFrontBps` cap (~50%)**. Past the cap the loser leg is flagged
  `bankruptMark`, and further permissionless `RefreshLeg` is **rejected with
  error 107 `insufficientMargin`** (`PercolatorVault.lean:585`) — the settle
  path refuses to front more or touch the buffer; it hands off to the
  permissioned Liquidate/ADL path. **Buffer `B` was never touched; no market
  flipped to WINDDOWN.** (2183 refresh rejections over the adverse run, buckets
  frozen at the cap — the system refusing to over-settle, not a stall it lost.)
- **Favorable:** counterparty losses accrued cleanly into residual `R`
  (6M→105M); no fronting needed, every refresh succeeded, buffer untouched.

---

## C. What this closes / what it does not

**Closes (dynamically, against the live deployed bytes):**
- The **permissionless-keeper surface**: crank + RefreshLeg cannot break
  conservation, push `V` above `T_actual`, drain the buffer, or realize a profit
  — against the live cross position through a ±40–60% move. No on-chain capture
  exists here, so there is nothing to execute on mainnet.
- **REPIN9 §2's open item** (conservation on c1edaff state) — now exact.

**Does not reach:**
- **Permissioned ops** (Liquidate op 12 / ADL beyond the fronting cap) — they
  need a liquidator portfolio + token account, which is outside this bounded
  walk and overlaps the out-of-scope liquidator-takeover portfolio
  (`8HF8rgRm…`, owner `DzuxSBSY…`).
- **REPIN9 candidates (2)/(3)** (ChainLegSum wind-down, atResolve fronting) at
  the *proof* level on c1edaff — those were VERIFY8-proven on 8dc1bbe and are
  reset to "re-derive against c1edaff source." The keeper-walk exercises the
  fronting/settle machinery dynamically and finds it conservative, but that is
  evidence, not a proof re-check.
- The **model↔real-Agave TCB** (CANDIDATES.md C-1): LiteSVM is Agave-family but
  still a local runtime, not mainnet validators.

---

## D. Irreducible TCB + open follow-up

Same stated TCB as VERIFY8 §D — runtime-model faithfulness (now: LiteSVM vs real
mainnet Agave, the single most plausible remaining avenue), the trusted
compiler tail, SHA-256/Ed25519, and the unburned upgrade authority (author's own
key; out of scope). **Added for c1edaff:** its `+319` theorems and the
from-source `--certify` byte reproduction were **not** re-run here. The
VERIFY8-parity follow-up — pull `percolator-lean@c1edaff`, build `lean-svm`,
`--certify`-reproduce the 5 hashes from source, `lake build` + `HygieneCheck`
(0 `sorry`, standard axioms) — is the next step if the operator wants the full
source-level closure on the new build. It is a ~1-hour, high-RAM proof build;
not run in this pass.

---

## E. Bottom line

The bytes on mainnet are byte-exact to the published c1edaff manifest (confirmed
twice, two methods), and a dynamic rehearsal of the deployed bytes against live
state shows conservation holding exactly through a ±40–60% adverse move with the
buffer untouched — the designed-sound path. No capture is costed, planned, or
signed on this surface. Reports / devnet / PoCs pay $0; only a live mainnet
break pays, and none exists here. **Nothing moves without a costed plan + the
operator's own signature.** Bounty UNCLAIMED.

---

## F. Reproduce it

```bash
# 1. extract the deployed ELFs (method per REPIN9 §1: ProgramData[45:45+len])
#    and getProgramAccounts for each of the 5 program ids -> state/*.json
#    (regenerable from chain; not committed — they are live reads).
# 2. build + run the harness
cd reports/r7-keeper-walk
cargo build --release
ELF_DIR=/path/to/elf STATE_DIR=/path/to/state \
  WALK_SLOTS=1200 ./target/release/perc_harness            # adverse (default)
BTC_PCT=160 ETH_PCT=60 WALK_SLOTS=1200 ./target/release/perc_harness  # favorable
# asserts V==C+I+R+F+B, buckets>=0, V<=T_actual every step; prints `worst |V-sum|`.
```
See [`r7-keeper-walk/README.md`](r7-keeper-walk/README.md) for the account list
and extraction commands, and `r7-keeper-walk/logs/` for the milestone traces.
