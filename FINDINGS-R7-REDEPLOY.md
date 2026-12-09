# Round 7 — status and redeploy verification

## Status summary

- **Round 7 opened on the previous build** (the `8dc1bbe` line). Our
  re-pin and capture assessment of that build (REPIN8) concluded: **no
  new capturable bug** — conservation `V == SPL == C + I + R + F + B`
  held exactly on live reads, and the headline cross-margin
  bankrupt → buffer path is **keeper-race-bounded → disclosure-grade**
  (it needs a real volatility event plus a keeper outage, neither
  schedulable). Reports pay $0; the bounty remained unclaimed on that
  build.
- **The c1edaff redeploy landed 2026-12-09 13:12Z** — an in-place
  upgrade of all five mainnet programs to percolator-lean `c1edaff`
  (Typed-DSL core, #42/#45/#46 fixes, ADL_MIN wind-down, matcher
  ADL-skew fix), announced in percolator-cli `2656166f`. We verified it
  on-chain the same morning: **all five programs byte-exact** against
  the new manifest, prize buffers untouched (full record below).
- **Our sentinel has been re-pinned** to the c1edaff set.
- **The hunt continues against the new build.** Analysis derived
  against the old build does not carry over to the Typed-DSL rewrite
  and is being re-derived against the c1edaff source.

---

# REPIN9 — Round 7 in-place redeploy to c1edaff: on-chain verification

Date: 2026-12-09, verified ~08:36 EST (reads via stored Helius mainnet
helper; current slot at read time **479415500**). Trigger: percolator-cli
master `2656166f` — "Round 7: in-place upgrade of all five mainnet programs
to percolator-lean c1edaff (Typed-DSL core, #42/#45/#46 fixes, ADL_MIN
wind-down, matcher ADL-skew fix); manifest hashes + README". New manifest =
`lean-mainnet-v4.json` at cli `2656166f` (`commit: c1edaff`,
`upgradedAt: 2026-12-09T13:12Z in-place 8dc1bbe->c1edaff`). Method identical
to REPIN8 §2: ProgramData account via the program account, ELF =
ProgramData[45 : 45+len], sha256, remainder must be all-zero.

## 1. Per-program verdict — ALL FIVE UPGRADED ✅

Upgrade authority on all five = `A3Mu2nQdjJXhJkuUDBbF2BdvgDs5KodNE9XsetXNMrCK`
(unmoved, unburned). Remainder past each ELF is all-zero on all five.

| program | id | old hash (REPIN8, 8dc1bbe line) | new manifest hash (c1edaff) | live hash | live last_deployed_slot | verdict |
|---|---|---|---|---|---|---|
| percolator (core) | `HYFrkpedXyt3sbUVx1BRaN8NifWyRtJR2u7DBJFxphFn` | `b5c6ff8b…` (97416 B) | `723105606b8e60285ef1186a20ac4f02583e14515cb58e329aac29d2a3bdc650` (86944 B) | `72310560…` ✅ exact | 479408715 | **UPGRADED** |
| oracle_adapter | `DDBZLhYyyxXsPGnTZXk8ncvY5ePk2zRXb9NpzdWSYMuU` | `2f060ed9…` (20368 B) | `2b94c0adf61de778e4ed596f401df5a9d114329bdf39da2dac293a87ae32d5a0` (22224 B) | `2b94c0ad…` ✅ exact | 479408338 | **UPGRADED** |
| reward_module | `FZvzefaXuLqXgZnWABdshXudXosZi1W8T4U1AEnmDRXV` | `7f067ab8…` (23560 B) | `f30c0f6695b210072bee05fcb94ff51664050398f6318da6f2df913c403e9608` (24040 B) | `f30c0f66…` ✅ exact | 479408431 | **UPGRADED** |
| insurance_module | `8sBbYVTLMaxKKo4BRiWQGkeyVoVoZU5ynDkpFcre7qpB` | `013d3dac…` (16256 B) | `59514756634c1b57434ef37ad046a23384f8551620fab38274538d8ebc533667` (16264 B) | `59514756…` ✅ exact | 479408553 | **UPGRADED** |
| oracle_amm_matcher | `C1sXGX9ud6n21sxGkYqxxVSamHZ6PZpa3bbbKHj8cHNB` | `1fb047e9…` (25656 B) | `f162e6926b2292fb54dfb71eb0fefe31c7d2f413ff7f4d74b4ab65ad7ab3156f` (25912 B) | `f162e692…` ✅ exact | 479408274 | **UPGRADED** |

ProgramData accounts: core `GiNdsCPtmjk2uURZSR3yREXZ6oaPEEJF7ZcuU7rngPCQ`
(107317 B), adapter `9YakmauD1WVJYvWPnXmX94sBEhjC8JDauEcvTTbj2bP8`,
reward `EMNcT65XQvjjq3dUbvF1dLnh4Qqcdv6KEJuC441eYPnG`,
insurance `CcyLNm9N7pNYdpguscbrZCkzzmDRRF36Bs6Wuj4zxMqn`,
matcher `9nBTuPjkZ8JroDNdqLSeD6Q5bJBFVsC3fy6rkTmm1bqt`.
All five last_deployed_slots cluster at 479408274–479408715 — consistent
with the manifest's `upgradedAt 2026-12-09T13:12Z`. No program is left on
the old build; none mismatches.

## 2. State spot-check (REPIN8 offsets, same read)

- BTC market 7 (`HprPdtPaADApABCWxPAXmMZJXAjeBPQuRbnNVSMy2MxP`): `status`@4
  = 0 ACTIVE, `insurance`@184 = **693420000**, `buffer`@400 = **693420000**
  — prizes #7/#8 intact post-upgrade.
- ETH market 8 (`A2HrP93uQvwydFFdb1u77CZE3thgN2zn76zpjcp8B8sP`): same —
  ACTIVE, insurance = buffer = **693420000** — prizes #9/#10 intact.
- Cross portfolio `BeHkvUQNpmdqvWvjwShQaybCxjFemr8agrUJMSWhrb2J`: present,
  976 B, owned by the (new) core program.
- Full conservation `V == SPL == C+I+R+F+B` was **not** recomputed this
  pass (REPIN8 carries the SPL vault address only truncated); the four
  buffer/insurance prize amounts above are byte-identical to the REPIN8 pin.
  **→ Now closed in [`reports/VERIFY9-R7.md`](reports/VERIFY9-R7.md):**
  conservation is exact on the live c1edaff state (`V = SPL = C+I+R+F+B =
  6990421267`) and stays exact under a ±40–60% adverse keeper-driven mark walk.

## 3. Verdict

**The c1edaff build is live on mainnet — all five programs, byte-exact
against the 2656166f manifest.** The Round 7 hunt surface is now the
Typed-DSL core (55c7815 line) + c1edaff matcher, not 08abab6/8dc1bbe.
Any pin/sentinel still holding the REPIN8 hashes is stale (expected —
the sentinel was already halted).

**Open hunt candidates vs the new build (manifest/commit info only — no
source audit done here):**

- **(2) ChainLegSum pending invariant (Op 13 windDown singleLeg oi-snap) —
  DOES NOT CARRY OVER AS-IS.** The candidate was derived against the
  08abab6 wind-down. The c1edaff announcement explicitly changes this
  surface ("ADL_MIN wind-down"), and the core is a full Typed-DSL rewrite
  (55c7815), so the 08abab6 Op 13 path the invariant was stated on no
  longer exists in that form. Whether an equivalent desync exists in the
  new wind-down is unknown from manifest data — the candidate must be
  re-derived against the c1edaff source before any LiteSVM rehearsal.
- **(3) frontLoss: atResolve + own-winner fronting — DOES NOT CARRY OVER
  AS-IS.** Same reason: the front/repay/firewall analysis was read off
  08abab6 `Program.lean` settle/front/repay. The new core reworks the
  ADL/insurance interaction (#42/#45/#46 fix line, ADL_MIN wind-down,
  matcher ADL no-skew), so the specific sequence priced in REPIN8 §5b(3)
  cannot be assumed present. Re-derivation against c1edaff source is
  required; from the manifest alone there is no evidence either way.

**Bottom line:** redeploy confirmed 5/5; prize buffers untouched by the
upgrade; both open candidates reset to "re-derive against c1edaff" —
nothing from the 08abab6 analysis should be rehearsed against the new ELF
without that step. Nothing here authorizes a send.
