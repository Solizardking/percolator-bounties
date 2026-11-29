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
- **Round 4 — UNCLAIMED (the live hunt).** No capture has occurred. The
  prize set tracked at the last read (2026-11-29) is **$422.99 USDC**
  and intact; conservation has held exactly at every sample. The work:
  four execution windows, three deepdives, five re-pins, two fuzz
  campaigns (286,757 fork transactions, zero oracle hits), and one
  upstream issue (#124) investigated to a fork-proven dead end — which
  upstream then fixed in core build #5. → https://bounty.clawdcompute.us/round4

## What's here

- [`VECTOR-MAP.md`](VECTOR-MAP.md) — the Round 4 consolidated map:
  3 vectors alive (monitor-only), 19 dead with the one-line reason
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
- [`site/`](site/) — the sources of the interactive pages served at
  bounty.clawdcompute.us: `round4.html` (/round4), `round3.html`
  (/round3), `round2.html` (/round2).

## Method

- Read the live accounts and the deployed ELF before theorizing;
  re-hash before trusting any earlier note. **Bytes over claims** —
  including our own (see the REPIN2 correction).
- Everything execution-shaped runs on a local fork of live state first.
  Zero-loss gate: no mainnet signature until a full mainnet-parameter
  simulation of the exact observed pattern clears.
- The standing sentinel is **monitor-only with its trigger disabled**.
  This record is research and monitoring; it is not a how-to for arming
  anything, and the live mechanics are deliberately not documented here.

## Ground rules of the hunt

- The bounty pays only on an actual on-chain capture. Reports are not
  paid; simulations claim nothing.
- Public addresses in these reports are on-chain public data. No keys,
  no credentials, no RPC endpoints with embedded keys are in this repo —
  the tree was grepped for key/token/secret patterns before publishing.

*Part of the Clawd ecosystem — [clawdcompute.us](https://clawdcompute.us).
$CLAWD: `8cHzQHUS2s2h8TzCmfqPKYiM4dSt4roa3n7MyRLApump`.*
