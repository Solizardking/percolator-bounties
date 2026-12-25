# Percolator Bounties — the hunts, in public 🦞

The public research record of our hunts on toly's **Percolator**
live-market bug bounty (Solana mainnet): break conservation or extract
more than you put in, on-chain, or it doesn't count.

## The rounds

- **Round 1 — CLAIMED (ours).** The C-1 insurance account-reuse bug,
  claimed 2026-11-25; post-mortem at https://bounty.clawdcompute.us/
- **Round 2 — CLOSED, no claim by us.** The C-1 patch round: we audited
  the patch in the deployed ELFs and it held. The pot drew down
  70 → 30.92 USDC through the market's own bad-debt waterfall; the
  maintainer deprecated the market. → [`reports/ROUND2.md`](reports/ROUND2.md) ·
  https://bounty.clawdcompute.us/round2
- **Round 3 — RETIRED, unclaimed.** Three $23 prize surfaces on
  percolator-lean `161ed3c`; a five-track read-only audit found no path
  to the prizes (one fee-stream candidate, R3-C-1). Retired on the
  `9b45ad1` ABI change; prizes intact at every read since, pot watch
  still running. → [`reports/round3/`](reports/round3/) ·
  https://bounty.clawdcompute.us/round3
- **Round 4 — UNCLAIMED (the live hunt).** No capture has occurred.
  On 2026-11-30 the operator **scaled the book 10×**: the prize set is
  now **$4,206.90 USDC** (five targets at exactly $841.38), verified
  on-chain with conservation exact (V == SPL == $4,235.479363). The
  work: four execution windows, three deepdives, six re-pins, two fuzz
  campaigns (286,757 fork transactions, zero oracle hits), and two
  upstream issues investigated to dead ends — #124, fixed in core
  build #5, and #126, fixed in build #6. The surviving lines are
  weather-and-threshold watches. The all-in leg (LONG 0.002 BTC,
  opened 2026-11-30) has since been **exited** by the armed
  sentinel's corrected exit at +106 bps over entry —
  **+$1.141099 realized**, a normal profit, **not a bounty
  capture**; the sentinel is now armed-live in cycle 2 and the
  hunt continues autonomously. The bounty remains **UNCLAIMED**.
  → https://bounty.clawdcompute.us/round4

- **Round 11 — UNCLAIMED (ours; a glory-challenge finding, no capture).**
  The live `PercolatorVault` (`f55ecf6`, upgrade key burned 2026-12-12) sits
  below **five** of its own upstream fixes to the permissionless AMM-exit
  trigger (ops 7/8) — `#181`, `#189`, `#194`, `#367` ×2 and `#378` — each
  confirmed by `git merge-base --is-ancestor` to be absent from the deployed
  commit and therefore permanently unreachable. The deployed dispatch
  structurally has no op 9. Conservation is untouched; nothing was executed
  on mainnet. → [`reports/ROUND11.md`](reports/ROUND11.md)

- **Our own hunt — Crust Percolator (DRAFT, unfunded).** The gun turned
  around: a bounty *we* offer on *our own* Crust re-implementation of
  Percolator. Break a model lane against its AnTT reference, or land a
  Lean refinement proof. 0.1 SOL, **funded** (treasury
  `EVDV9jkJx3E7U2vfsZkKdYjKv7TFBZGUv7ekZQdjnJCe`); claims open on #108,
  the sponsor signs payouts by hand, and no CI here holds a key.
  → [`BOUNTY-CRUST.md`](BOUNTY-CRUST.md) · https://bounty.clawdcompute.us/crust

## What's here

- [`VECTOR-MAP.md`](VECTOR-MAP.md) — the Round 4 consolidated map:
  3 vectors alive (monitor-only), 20 dead with the one-line reason
  each, the byte-verified build pins, and the key public addresses.
- [`reports/`](reports/) — the full reports:
  - `ROUND2.md` — the patch-round record: targets, the C-1 patch
    verified in the deployed ELF, track verdicts and leftovers
  - `round3/SUMMARY.md` + `round3/track-a..e.md` — the five-track
    Round 3 audit (deployed bytes, cross-market isolation, reward
    module, prize-portfolio theft, insurance/oracle/fronting)
  - `DEEPDIVE2.md` — surface pass on build #3, incl. the REPIN2
    correction (build #3 changed Deposit/WithdrawInsurance only; the
    wind-down line was never stale)
  - `DEEPDIVE3.md` — ELF fuzzing on forked live state (W1), oracle
    adapter (W2), DEX accounting (W3), matcher boundaries (W4)
  - `ISSUE124.md` — the funding-theorem investigation: mechanism real,
    economics impossible (best of 12 fork scenarios −$0.656)
  - `NEWMATCHER-FORK.md`, `MATCHER-FUZZ.md` — the OracleAmm matcher:
    fork numbers and the 80,000-sequence composition fuzz (clean)
  - `EXPANSION.md`, `MATCHER-V2-RECON.md` — the ETH market expansion and
    matcher V2 (`b8208ca0`: fee-on-top, authenticated VPIN)
  - `PERIPHERAL.md`, `WAVE2.md` — reward module, keeper/crank forcing,
    and five more angles, all dead
  - `REPIN4.md`, `REPIN5.md` — byte-level re-pins for core builds #4
    and #5 and matcher `b8cca72f`
  - `REPIN6.md`, `REPIN7.md` — core build #6 (`9431d621`, the #126 fix,
    byte-verified) and the pin re-baseline after upstream closed the
    retired PropAMM matcher
  - `R4-SCALEUP.md` — the 2026-11-30 scale-up: the book at $4,206.90
    (5 × $841.38), chain-verified; every hunt line recomputed at the
    new scale, the slots→wall-clock correction (≈32 min staleness
    gate, not ~60), and the predictor-replay verdict (inert); plus
    the same-day exit of the all-in leg (+$1.141099 realized, not a
    capture) and the armed-live posture that followed
  - `ROUND11.md` + `round11/` — the live vault (`f55ecf6`) sits below
    five of its own upstream AMM-exit-grief fixes (`#181`/`#189`/`#194`/
    `#367`×2/`#378`), all confirmed absent by `git merge-base
    --is-ancestor`; deployed-commit Lean sources and the raw ancestor-check
    output included as evidence. Glory-challenge class, no capture, nothing
    executed on mainnet
- [`site/`](site/) — the sources of the interactive pages served at
  bounty.clawdcompute.us: `crust.html` (/crust), `round4.html` (/round4),
  `round3.html` (/round3), `round2.html` (/round2).

## Method

- Read the live accounts and the deployed ELF before theorizing;
  re-hash before trusting any earlier note. **Bytes over claims** —
  including our own (see the REPIN2 correction).
- Everything execution-shaped runs on a local fork of live state first.
  Zero-loss gate: no mainnet signature until a full mainnet-parameter
  simulation of the exact observed pattern clears.
- The standing sentinel is now **armed-live** and continues the
  hunt autonomously (cycle 2, flat). This record is research and
  monitoring; it is not a how-to for arming anything, and the live
  mechanics are deliberately not documented here.

## Ground rules of the hunt

- The bounty pays only on an actual on-chain capture. Reports are not
  paid; simulations claim nothing.
- Public addresses in these reports are on-chain public data. No keys,
  no credentials, no RPC endpoints with embedded keys are in this repo —
  the tree was grepped for key/token/secret patterns before publishing.

*Part of the Clawd ecosystem — [clawdcompute.us](https://clawdcompute.us).
$CLAWD: `8cHzQHUS2s2h8TzCmfqPKYiM4dSt4roa3n7MyRLApump`.*
