# MATCHER-FUZZ — stateful fuzz of the matcher↔core composition (core build #4 + OracleAmm b8208ca0)

**Verdict: NO BREAKTHROUGH. The composition is clean.** 60,000 randomized stateful sequences
(plus one 20,000-sequence control) against the LANDED builds produced **zero conservation
breaks** and **zero positive extraction under a tracking feed, a chaos feed, or a static
honest feed**. Every positive sequence is fully explained by one of two already-known,
non-bug mechanisms: (1) the frozen-feed residual (weather-gated, known since NEWMATCHER-FORK),
which merely scales with clip size, and (2) an in-fork oracle-authority artifact (the harness
itself held the core oracle key and moved the mark mid-sequence — impossible for a mainnet
attacker), proven by a controlled re-run. Fee-on-top, authenticated VPIN, cross-market
interplay, and zero-crossing flips all fuzz DEAD.

## Harness

- Crate: `deepdive3/mfuzz/` (binary `svm-runner`, built with `cargo +nightly-2026-08-21`),
  derived from the NEWMATCHER-FORK harness (`deepdive3/nmfork/`) — same LiteSVM fork loader,
  same account scaffolding, same conservation checker. Fork state: mainnet snapshot at slot
  **475,147,142** (`nmfork/fork_state.tsv/.json`), ELFs byte-identical to the landed builds:
  - core `EUj4Jj8SY3MpkboazJWLeUMmZjCAwwaUhkAGXZQNfLnB` build #4 (3faf5b3), ELF sha256 `99de7e3e…`
  - matcher `D9P5AejHuUh2ztuiGsey4qdBiUnMYwYN3SrGDr1ZAgo7` b8208ca0 (zero-trimmed ELF sha256 `24fa0281…`;
    ProgramData slot 475,144,491, unpadded-ELF sha `b5c3b57a…`), ctx `9Uma1UzFPj3oV1snyR9XqGWs4pCSa36aquQBpwJbDYtJ`
  - feed program `GAtaoDQ8xE3JabMgcJj79PMwQTZLWfp9eZbJ1sTzR2zX`, ELF sha256 `58a6e753…`
- Attacker mirrors the real attack portfolio: fresh portfolio, 13.0 USDC deposited, 7.0 USDC
  left in the wallet; extraction baseline net0 = 20,000,000 atoms (the $13.00 portfolio +
  $0.682003 wallet balance of `percolator-r4`, scaled to the fork standup's 20.0 total).
  Self-test reproduces NEWMATCHER-FORK case E1 exactly (round trip net_delta = −65,233).
- Snapshot/restore per sequence (W1 pattern): full account snapshot after setup, restored
  after every sequence; slot is monotonic across sequences (all staleness is relative).
- Per sequence: regime ∈ {Sync, Tracking, Frozen, Chaos} (uniform), per-market dislocation
  bps ∈ {0, ±10, ±25, ±50, ±60, ±100, ±200, ±350, ±500} defining a "spot" target, then
  4–18 randomized ops:
  - **fills (52%)** — core `TradeWithMatcher` mode 4 (netted) on BTC mkt 1 / ETH mkt 6, both
    directions, quantities straddling the caps (BTC {1…5000} around 200; ETH {1…120000}
    around 7,200), limit 0 or sentinel-style mark ±35 bps; 22% of fills repeat as 2–6×
    **bursts** (VPIN-saturation attempts via legitimate LP flow); the other market's account
    is appended to extras whenever a leg is open there (leg-freshness rule)
  - **direct Quote calls (11%)** — permissionless matcher op 2, accounts [ctx W, feed,
    lpPortfolio], wire format per `handleOracleAmmQuote`; adversarial fields: markP perturbed
    {0, ±100, ±500, ±2000} bps, lpCapital ∈ {0, LP-scale, u64::MAX}, seq ∈ {0, 1, u64::MAX,
    random}, modes {0, 1, 4}, ramping flag
  - **feed writes (9%)** — per regime; Chaos writes random divergence (±500 bps), confidence
    {0, 10, 100, 150, 500} bps, publish-slot age {0…2000} slots (straddling the 150-slot cap)
  - **warps (10%)** — +{1, 2, 10, 75, 149, 150, 151, 300, 1000} slots
  - **mark nudges (9%)** — core `UpdateOracle` in ≤0.49% steps toward spot (the harness holds
    the oracle authority in-fork; see the artifact discussion below)
  - **refresh (9%)**
- **Invariants after EVERY op**: conservation `V == SPL == C + I + R + S + totalRewards`
  exact (same checker as NEWMATCHER-FORK, structural gaps ins=0 / r=0 on this snapshot).
- Exit phase per sequence: keeper-revival convergence (Frozen/Tracking) or feed re-pin to
  mark (Sync/Chaos), flatten all legs on both markets, refresh, withdraw all capital.
  Extraction = final attacker net − net0, classified only when fully flat (open-ended
  sequences are counted separately and never classified).

## Runs

| run | mode | seqs | fills ok/err | quotes ok/err | cons. breaks | max net: Sync | Tracking | Frozen | Chaos | pos seqs |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | seed 0xb8208ca0, nudges on | 20,000 | 16,023 / 198,327 | 11,074 / 13,111 | **0** | +28,003 | **0** | +2,530,115 | **0** | 77 (65 in-envelope) |
| 4 | seed 0xc0ffee, nudges on | 20,000 | 16,181 / 198,715 | 11,234 / 12,955 | **0** | +13,213 | **0** | +2,406,267 | **0** | 101 (90 in-envelope) |
| 3 | seed 0xb8208ca0, **flat nudges** (oracle kept live, zero price movement) | 20,000 | 21,759 / 192,591 | 11,106 / 13,079 | **0** | **0** | **0** | +3,349,778 | **0** | 173 (149 in-envelope) |
| 2 | control: nudges off entirely | 20,000 | 121 / 214,229 | 11,515 / 12,670 | 0 | 0 | 0 | 0 | 0 | 0 |

Run 2 is a methodological control only: with no oracle writes at all, the core oracle goes
stale as the slot advances and almost no fills execute (121) — it carries no weight either
way. Run 3 is the decisive control: identical seed and sequences to Run 1, oracle kept live
by rewriting the *current* mark (zero price movement), fills ok actually *higher* (21,759) —
and every Sync positive disappears.

Totals (runs 1+3+4): **60,000 sequences, 53,963 executed fills, 33,414 executed direct
quotes, ~590,000 reverted adversarial attempts, 0 conservation breaks**, 3,932 open-ended
sequences (6.6%, legs unclosable at sequence end — typically stale-feed 300s during exit;
excluded from extraction classification, conservation still checked and exact).

## The two apparent positives, dissected

### 1. "Sync" positives (Runs 1 & 4 only) — harness artifact, NOT a bug

Two recorded traces (Run 1 seq 1633: +2,910 atoms; seq 6327: +28,003 atoms; Run 4 max
+13,213). In each, the attacker's fills executed at feed == mark (zero dislocation), and the
entire profit accrued from **mark appreciation after entry** — appreciation the harness
itself injected via its mark-nudge ops (in-fork, the attacker keypair is patched in as the
core oracle authority so scenarios can move the mark; on mainnet that key is the keeper's).
This is ordinary directional PnL against the LP under an exogenous price move, settled
exactly as designed, conservation intact — the same reason NEWMATCHER-FORK's baseline case E
is negative absent a move: the ~30 bps entry friction is the LP's edge, and a subsequent
+500 bps move pays the long. **Proof**: Run 3 (flat-nudge control, same seed) removes price
movement while keeping the oracle live → Sync max net = 0 across 20,000 sequences with more
executed fills than Run 1. A mainnet attacker cannot move the core oracle; with a tracking
feed they also cannot buy below spot (worst-of-two + surcharge), which is why Tracking max
net = 0 in every run.

### 2. Frozen positives (all runs) — the known residual, size-scaled, still weather-gated

Frozen-regime positives (77→173 per run depending on mode) are the NEWMATCHER-FORK case-A
mechanism: enter at a frozen feed+mark, exit after keeper revival converges the mark to
spot. The fuzz extends the fork's per-clip numbers in one respect worth stating precisely:
**the residual is not a fixed ~$0.94 cap — it scales ~linearly with clip size × dislocation.**
Max observed: **+3,349,778 atoms (+$3.35)** at −500 bps with repeated 120,000-raw ETH burst
clips (vs the fork's +$0.94 for a single 200-raw BTC clip at +200 bps, no-limit). 149–90
sequences per run landed inside the fork's per-clip envelope (≤ +938,711 atoms); the rest
are the same mechanism at larger size/dislocation, not a different one. Every frozen
positive required, in-sequence: feed and mark frozen while "spot" sat 55–500 bps away, fills
inside the freshness window, and a keeper revival to exit. On mainnet the 150-slot feed-age
cap shrinks the entry window to ~60 s after the keeper's last feed write (fork-measured:
age 151 → error 300), and the exit needs the keeper back — i.e., exactly the wind-down-class
weather bet already on watch. Conservation held in every frozen sequence; the LP/insurance
bore the loss as mark-to-market settlement, not as an accounting break. **Not a composition
bug; no new claim path.** (The fuzz's Frozen feed writes model the stale-price/fresh-
timestamp upper bound — a keeper re-pinning the same stale price — which is the most
favorable variant for the attacker and still yields only this.)

## Verdict per surface

- **Fee-on-top accounting (+2 bps on inventory-increasing fills): DEAD.** Thousands of
  zero-crossing flips (netted fills crossing the attacker's zero, bursts flipping the LP's
  inventory sign, partial closes straddling the boundary) across both markets; no sequence
  extracted value attributable to the fee treatment, and with oracle drift removed the taker
  is net-negative at zero dislocation in 100% of Sync sequences (max net exactly 0).
- **VPIN accounting (authenticated flow EWMA): DEAD.** 33,414 executed direct Quote calls —
  including perturbed markP (±2000 bps), lpCapital ∈ {0, u64::MAX}, seq ∈ {0, 1, u64::MAX} —
  interleaved fill→quote→fill, plus burst saturation via legitimate fills. No quote-only or
  burst-assisted sequence ended positive in Sync/Tracking/Chaos under the flat control;
  direct quotes move no flow, confirming MATCHER-V2-RECON's Thm 7E read under composition.
- **Cross-market interplay (BTC 1 + ETH 6, shared portfolios): DEAD.** Interleaved two-market
  legs on one attacker portfolio and the shared LP portfolio throughout; no cross-market
  subsidy, no leg-freshness bypass, conservation exact after every op.
- **Zero-crossing flips: DEAD.** Netted mode-4 fills with quantities straddling open
  positions in both directions on both markets; fee-side and basis accounting settle clean —
  post-settle net ≤ 0 absent oracle drift or frozen dislocation, in all 60,000 sequences.
- **Conservation invariant: HELD.** 0 breaks in 80,000 sequences (60,000 substantive),
  checked after every op, including all adversarial orderings above.
- **Frozen-feed residual: CONFIRMED, size-scaled, unchanged in kind.** See dissection 2.
  Still gated on a keeper freeze + revival; still not executable at will; the +60 bps
  sentinel trigger stays un-re-armed (unchanged recommendation).

## Funding / premium check (market 6) — one line

Fresh read-only read (helius helper, slot 475,189,372): market 6 `premiumEwma` = 2^62 + 100
→ **premiumE6 = +100 (≈ +1 bp)**; BTC market 1 = +40 (≈ +0.4 bp); fork snapshot value was
exactly neutral (0). Premium has NOT moved materially — no funding-gaming re-check trigger;
the funding/EWMA line stays DEAD.

## Scope & rules compliance

Fork-only (LiteSVM on a mainnet state snapshot). Zero mainnet transactions, zero signatures
from `percolator-r4`; the only mainnet access was read-only `getAccountInfo`/`getSlot` via
`~/workspace/solana-rpc/helius_mainnet_rpc.py`. Sentinel, weather watcher, and their state
files untouched. Artifacts: `deepdive3/mfuzz/` (src/main.rs, fuzz-run1.log, fuzz-run2-nonudge.log,
fuzz-run3-flat.log, fuzz-run4-seed2.log).
