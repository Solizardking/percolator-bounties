# ROUND11 — vault AMM-exit grief: the deployed code sits below five of its own fixes

Date: 2026-12-25 (source/git audit; **no mainnet execution, no capture**)

## Status

**UNCLAIMED by us.** This is a liveness finding under the Rules' **glory
challenge** (DoS / prevent exits — credit only, no prize money), not a
conservation break. No funds were extracted, no transaction was sent, and
`V == C + I + R + F + B` is untouched by anything below.

## Summary

Round 11's `PercolatorVault` is deployed at Lean source commit `f55ecf6e`
and its upgrade authority has been burned (2026-12-12), so its code is
permanently final. Upstream `aeyakovenko/percolator-lean` has since landed
**five separate fixes** to exactly the permissionless AMM-exit-cooldown
mechanism (`RequestVaultAmmExit` / `CancelVaultAmmExit`, ops 7/8) that this
vault uses — two of them (`#189`, `#181`) land *before* `f55ecf6` was cut but
are still missing from it, and three more (`#194`, `#367` ×2, `#378`) land
after. All five are unreachable in the live program: the code is frozen, and
`git merge-base --is-ancestor` confirms none of the five commits is an
ancestor of the deployed commit.

## What's deployed

- Program: `percolator_vault` — `Cq38kesdQRnu6HZ75eLhcztcriRYCK32Rp2x1WvUjCxe`
- Lean source: `f55ecf6e1418a4035e3b4e20f526f3f6db8f493d` — "vault: enforce
  live-mark on deposits and un-griefable AMM exit/cancel with pending-share
  accounting" (2026-12-11 18:42 UTC)
- sha256 at burn: `0540bf83f3cb6eef6d61ac1b7d996e31f36f10970facc004f21a49c1114332ed`
  — burn tx `n42ENPDCTsKJnerVrA6Bevvt5HjVdRxpwknsjYeAyuH8wNg6GBeCAFPdhA6b4hwJgfpzMLB644CTQWDW2fapmgN`
  (~2026-12-12 01:35 UTC)
- `f55ecf6e` **is** a linear ancestor of upstream HEAD (`git merge-base
  --is-ancestor f55ecf6e HEAD` → true), so what follows is later work on the
  same line, not a divergent branch.
- Confirmed structurally: the deployed `dispatch` handles **ops 0–8 only.
  There is no op 9.**

Full reproduction commands and their output:
[`round11/ancestor-check.txt`](round11/ancestor-check.txt).

## The five fixes that can never reach it

| commit | date | title (verbatim) |
|---|---|---|
| `12262dc5` | 2026-12-15 | fix(Vault): #181 reject CancelVaultAmmExit after unlock while totalPendingShares > 0 |
| `a5dd64bb` | 2026-12-15 | fix(Vault,Verify): #189 reject CancelVaultAmmExit while totalPendingShares > 0 |
| `14c4c525` | 2026-12-16 | fix(#194): vault Op 9 SettleMaturedWithdrawVault so dust pending cannot pin the AMM exit |
| `fb781d85` | 2026-12-22 | fix(#367): a dust request can no longer keep Op 8 from reopening the AMM |
| `1ca509f0` | 2026-12-22 | fix(#367): bind Ops 7/8 to the configured AMM context and prove the pre-arm gate |
| `5dc01fcb` | 2026-12-22 | fix(#378): a cancel can no longer shrink the armed snapshot to a dust remnant |

Each is a repeated attempt at the same underlying problem (`#181` → `#189` →
`#194` → `#367` → `#378`), which is itself evidence this mechanism was hard
to get right even with iteration — and round 11 shipped before the first
pass completed.

## The mechanism (deployed vault `f55ecf6` + its bound matcher, round-10 code `e9d9b6f`)

1. `DepositVault` (op 2) is permissionless — any wallet may open a fresh
   `VaultReceipt` with a deposit (only the *first-ever* deposit into the
   vault has a minimum size floor; later receipts don't).
2. `RequestWithdrawVault` (op 5) is signed only by that receipt's own owner
   and adds the queued shares to `vault.totalPendingShares` — one counter,
   shared across every receipt, with no reconciliation to whether a given
   request is ever meant to be completed.
3. `RequestVaultAmmExit` (op 7) is **permissionless — no signer at all**
   (confirmed: `handleRequestVaultAmmExit` has no `isSigner` check anywhere).
   It CPIs into the matcher's exit-cooldown, vault-PDA-signed, whenever
   `totalPendingShares > 0` AND (`pendingValue > freeCapital` OR
   (`totalIm > 0` AND `totalIm > remainingEquity / 5`)), where
   `remainingEquity = totalCapital − pendingValue`. Because `remainingEquity`
   strictly falls as more shares are queued, this gate can always eventually
   be tripped — by queuing enough small requests — whenever the vault carries
   any open inventory (`totalIm > 0`), which is its normal state as the
   bound AMM's counterparty.
4. Once tripped, the matcher's `RequestAmmExit` sets
   `exitUnlockSlot = curSlot + cooldownSlots`; from that slot on,
   **inventory-increasing quotes fail** (`AErr.paused`) — the AMM can only
   reduce its existing inventory from then on.
5. `CancelVaultAmmExit` (op 8), also permissionless, only succeeds while
   `totalPendingShares == 0` or that same shortfall test is false. The
   deployed vault has **no op 9** and no other path to expire, settle, or
   sweep a stale pending-withdrawal request. If even one dust request is
   left outstanding — and its owner has no obligation, and no incentive, to
   ever call `WithdrawVault` on it — the shortfall persists forever and op 8
   can never clear it. This is precisely what upstream `#194` and `#367` are
   titled as fixing.

## What this is / is not

- **IS**: a structurally confirmed path to a permissionless, permanent
  partial liveness break of the round-11 AMM market maker — the Rules'
  glory challenge ("push a market/AMM into a state only a program upgrade
  could undo; since 2026-12-12 none is possible, so it is permanent on
  these ids"). It reads as *preventing the AMM from reopening to new
  inventory*, not as trapping anyone's existing funds — reduce-only fills,
  bilateral closes, and dead-feed wind-down all remain available.
- **IS NOT** a conservation break. Nothing above moves a dollar.
- **NOT YET numerically pinned.** How many shares must be queued to trip the
  op-7 gate depends on the live vault's `totalCap` / `totalIm` /
  `totalShares` (`PercolatorVault` account `2prRYKruW1N9GdeT3fGHq3hBW3hmNHVjxzvkwuhSu8UU`).
  That needs an on-chain account read, which has not been done.
- **NOT EXECUTED.** No deposit, no withdrawal request, no exit trigger has
  been sent. Everything above is a source/git-history claim, reproducible
  without touching mainnet.

## Also triaged this round, not a lead

- **`#454`** (the headline open proof gap — the maker's fill price isn't
  proven to beat the *real* price across both programs, only Core's mark).
  Real as stale-mark latency arbitrage against the vault AMM (~$3,563 of
  exposure), but conservation-preserving and explicitly excluded by the
  Rules ("trading well against our market maker" is not a win). Dropped.
- **Proven surface** (Core, insurance/buffer pools, reward module, oracle
  adapter, PropAMM promises): clean. No `sorry`, no `admit` tactic, no extra
  `axiom`, no `native_decide` anywhere in `Percolator/*.lean`; the axiom
  audit covers the whole tree on Lean's three kernel axioms only. A $
  conservation break would have to live in an *assumption*
  (lean-svm's SVM model, or the compiler-certification step), not in an
  unproved theorem — out of scope for a source read.
- **Compute-unit DoS**: round 11's required-path loops are bounded by the
  fixed 2-market leg count; no attacker-scalable loop found.

## Method note

Per this repo's own rule — bytes/commits over claims. Every factual claim
above reproduces directly from `git show` / `git merge-base` / `git log`
against `https://github.com/aeyakovenko/percolator-lean`, cross-checked
against the pinned hashes in `percolator-cli`'s `lean-mainnet-v8.json` and
README. No on-chain read was needed to establish any of it — only source
control history, which is why the numeric threshold (the one thing that
*does* need a live read) is called out above as still open.

## Evidence

Deployed-commit Lean source extracted verbatim with `git show <sha>:<path>`
(not trusted by file date — by commit identity):

- [`round11/PercolatorVault.f55ecf6.lean`](round11/PercolatorVault.f55ecf6.lean)
  — the deployed vault; op 0–8 dispatch, no op 9
- [`round11/OracleAmmMatcher.e9d9b6f.lean`](round11/OracleAmmMatcher.e9d9b6f.lean)
  — the deployed matcher; `RequestAmmExit`/`CancelAmmExit` (ops 3/4) and the
  `exitRequestSlot`/`exitUnlockSlot`/`paused` gate
- [`round11/PercolatorVault.fixed-2af7f078.lean`](round11/PercolatorVault.fixed-2af7f078.lean)
  — latest pre-"remove until after the port" vault source, i.e. after all
  five fixes above, for a side-by-side diff against the deployed file
- [`round11/ancestor-check.txt`](round11/ancestor-check.txt) — the
  reproduction commands and raw output for every ancestor check and the
  dispatch-table confirmation above
