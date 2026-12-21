# Crust Percolator verification hunt — our own bounty 🦞

**Status: FUNDED · CLAIMS OPENING SOON** — reward and claim-open status will be posted on [Crust#108](https://github.com/Solizardking/Crust/issues/108) before any claim is accepted.

The other rounds in this repo are us *hunting* toly's live Percolator
market — break conservation on-chain or it doesn't count. This hunt turns
the gun around: it is a bounty **we** offer on **our own** work, the Crust
re-implementation of Percolator. Same ethos, inverted. Bytes over claims —
now ours are the bytes on trial.

A Markdown file holds no SOL. The reward sits in a dedicated Solana treasury
the sponsor funds and signs from. The address below is the reserve; it is not
an escrow and triggers no automatic payout. The sponsor signs the eventual
payment by hand, in their own wallet. Nothing in this repo or its CI ever
holds a key — the pot-watch only reads this address.

| Field | Value |
| --- | --- |
| Hunt ID | CRUST-PERC-01 |
| Reward | 0.1 SOL total (split across the two tracks below) |
| Awards | One per track, first valid claim |
| Payout network | Solana mainnet-beta |
| Treasury (public address) | `EVDV9jkJx3E7U2vfsZkKdYjKv7TFBZGUv7ekZQdjnJCe` |
| Reserve (on-chain read) | 0.752383861 SOL at slot 484,080,024 — above the 0.1 floor |
| Opens / deadline (UTC) | Not open yet — to be posted on #108 |
| Submission / review contact | TBD — see below |
| Sponsor | the Clawd treasury above |

The treasury is funded and the pot-watch reads it every six hours. Claims are
**not open yet**: the sponsor will post the reward amount, the claim-open date
and the submission contact on
[issue Solizardking/Crust#108](https://github.com/Solizardking/Crust/issues/108)
before accepting any claim. Noting interest there now (as some already have)
coordinates the work but is not a claim and earns nothing until claims open.
Do not send SOL to any address from an unsolicited reply, and verify the
treasury address against this file's git history before trusting it.

## What's on trial

The Crust port of Percolator, as model agreement over the recorded `Abi.antt`
fixtures. Two frozen targets:

- **percolator-rattle**, branch `crust` at
  [`8e9aa23`](https://github.com/Solizardking/percolator-rattle/commit/8e9aa230ed63de7d8e5b1ff879d93db4899c966d).
  Seven model lanes — Vault Op 9 (settle, pre-NAV, payout tail), Vault Ops
  5/6, Insurance dispatch + Ops 3/4/5, Insurance Ops 1/2 (deposit/withdraw),
  and the linked Core Ops 9/25 + SPL TransferChecked chain. Each lane runs
  the Crust interpreter and its generated Python against a literal oracle of
  the AnTT lists, and `crust/verify_op9_receipts.py` reports
  `All 7 receipts match`.
- **Crust private-perps admission**, branch
  `clawd/private-perps-dark-proof-pilot` at
  [`6fbabed`](https://github.com/Solizardking/Crust/commit/6fbabedb359b6f0d8654a6d5f5e16f9727efc58b):
  `examples/private-perps/admission.crust`, its 8,345-step replay, and
  `OrderAdmission.lean` (nine model-level theorems, Lean 4.36.0).

Every claim pins the exact commit it is against. A fix that moves the commit
does not retroactively void a claim already filed against the old one.

## Track A — Break it (the real hunt)

Find a case where the model-agreement claim is **false**: a concrete,
reproduced input on which a Crust model disagrees with the AnTT reference it
transcribes, or with the recorded `Abi.antt` bytes, and the replay does not
catch it. In plain terms — show a lane says "match" where the Crust model and
the upstream definition actually diverge.

What qualifies:

- A fixture or sequence where the Crust model and a faithful reading of the
  referenced AnTT list (`src/**`, svm-antt at the pinned commit) give
  different outcomes, error codes, written bytes or CPI instructions, and the
  lane's oracle agrees with the Crust model rather than the reference — i.e.
  the oracle transcription is wrong, not just the model.
- A mutation the `--mutants` step should reject but accepts, exposing a guard
  the replay never actually exercises.
- An integer edge (overflow, rounding, division) where the Crust model's
  result contradicts the AnTT semantics on a real input.

What does **not** qualify: disagreements with the deployed Solana programs,
sBPF, or any runtime — the targets are explicitly model agreement, not
runtime parity (see "Out of scope"). A reproduced discrepancy is a valid
claim even though these are our own models; honest counterexamples are the
point.

## Track B — Prove it

Close the gap the models leave open: a machine-checked Lean 4.36.0 refinement
binding the Crust source to its model, with real checked-u64 semantics. This
is the open bounty issue
[Solizardking/Crust#108](https://github.com/Solizardking/Crust/issues/108);
its three tiers (refinement proof, mechanized translation, adapter) define the
acceptance bar. A merged, kernel-checked proof with no `sorry`, no new axioms
beyond `propext`/`Quot.sound`/`Classical.choice`, and the `#print axioms`
output pasted, claims this track.

## Reproduce the targets

```sh
# percolator-rattle, crust @ 8e9aa23 — all seven lanes
python3 crust/verify_op9_receipts.py --crust-home /path/to/pinned/Crust --out-dir /tmp/r
# Crust private perps, pilot @ 6fbabed
PYTHONPATH=. python3 examples/private-perps/admission_replay.py
lean examples/private-perps/OrderAdmission.lean
```

The pinned Crust compiler is `2345bcda58620082a3b9cd96cdd43a7cbfd4ac36`; the
AnTT reference is `1c1f9414541822e4005f729cf5f044ca0394d94e`; svm-antt was read
at `0257302fc7e4acd4704ca69f3fd8af4973deaf75`. Re-hash before trusting any
note here, ours included.

## Claims and review

Submit through the published contact once the hunt opens, with the hunt ID,
the exact target commit, a one-command reproduction, and — for Track A — the
input, both outcomes, and which file and line of the reference it contradicts.
The sponsor timestamps complete submissions, reviews in order, and records a
reason for each acceptance or rejection. First valid claim per track takes
that track's award. A merged PR is not by itself a payout; the sponsor signs
the exact transfer by hand and records its finalized signature once.

## Out of scope

No live mainnet transactions, no private keys, no production data, no
penetration testing, no third-party systems. The targets are **offline model
agreement**, so the following are explicitly not claimable here: the deployed
Percolator, Core or token programs; sBPF or any ELF; PDA signer seeds;
executable flags; NAV freshness and the portfolio scan; and, for the
admission target, cryptography, encrypted intake, shielded balances, fills,
funding, liquidation and settlement. These are named gaps, not defects.

## Ground rules

- The bounty pays only on a reviewed, reproduced result. Reports are not paid;
  simulations claim nothing.
- No keys, credentials, wallet JSON, or RPC endpoints with embedded keys go in
  this repo or its CI. The pot-watch workflow is read-only against a public
  RPC and signs nothing. The sponsor funds and pays from their own wallet.
- Public addresses here are on-chain public data. Do not post suspected
  security findings about any *live* system on a PR or social media.

*Part of the Clawd ecosystem — [clawdcompute.us](https://clawdcompute.us) ·
hunt page: https://bounty.clawdcompute.us/crust ·
$CLAWD: `8cHzQHUS2s2h8TzCmfqPKYiM4dSt4roa3n7MyRLApump`.*
