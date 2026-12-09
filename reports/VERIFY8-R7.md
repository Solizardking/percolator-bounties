# VERIFY8 — Round 7 independent verification (bytes + proofs)

Date: 2026-12-09. Companion to [`REPIN8-R7.md`](REPIN8-R7.md).
Goal: stop trusting the author's published claims and *independently reproduce*
them in a fresh cloud container — (A) that the Lean source compiles to the exact
bytes deployed on mainnet, and (B) that the accompanying proofs actually hold
(0 `sorry`, standard kernel axioms only). Read-only throughout: no keys, no
transactions, nothing signed.

Pins: cli `aeyakovenko/percolator-cli@7b54d16`, manifest `lean-mainnet-v4.json`
(`commit: 8dc1bbe`), Lean source `aeyakovenko/percolator-lean@2b95b41`
(2026-12-09), world model `aeyakovenko/lean-svm@0bf03527`. On-chain reads at
slot 479231547 (programs/state) and 479231920 (SPL vault), via Helius mainnet.

---

## 0. Environment

Fresh container, nothing pre-installed. Toolchain `leanprover/lean4:v4.36.0`
pulled from GitHub releases (the `*.lean-lang.org` hosts are blocked by the
egress policy; GitHub is reachable, so **no network-policy change was needed**).
`lean-svm` is a GitHub git dependency — cloned and **built from source** (244 MB
`lean-svm` binary, 164 targets, 0 errors); no prebuilt compiler is trusted.
Box: 4 vCPU, 15 GiB RAM (+31 GiB swap added for the two largest proof files).

---

## A. Byte reproduction — deployed mainnet code == certified compile of source

Method: build the 5 on-chain program modules' oleans, then compile each through
the author's certified lowering (`lean-svm build <Mod> <Mod>.entrypoint -o X.so
--certify`) and `sha256sum`. Compare to the bytes verified on-chain from each
program's ProgramData account (REPIN8 §2).

| program | sBPF instrs | verified opt pass steps | ELF size | sha256 (on-chain == my compile) |
|---|---:|---:|---:|---|
| percolator (core) | 12,135 | 682 | 97,416 B | `b5c6ff8d…dc7ad14f` ✅ |
| oracle_adapter | 2,504 | 145 | 20,368 B | `2f060ed9…2221a9ef` ✅ |
| reward_module | 2,903 | 315 | 23,560 B | `7f067ab8…755a279c` ✅ |
| insurance_module | 1,990 | 160 | 16,256 B | `013d3dac…33e0ff2c` ✅ |
| oracle_amm_matcher | 3,165 | 235 | 25,656 B | `1fb047e9…1aa56f02f` ✅ |

**All five byte-for-byte.** On my own compile the per-program certification
chain reported: `certifyLoweredProg = true`, `validateOptProgram = true`
(N verified pass steps), and `validateProgramRefinement = true` — *shipped ELF =
certified pre-peephole ELF, 0 unverified peephole rewrites*. `.rodata` 0 B,
heap 0 B (zero-allocation).

Chain established, author-trust-free:
**readable source → independent `--certify` compile → byte-identical ELF →
ProgramData deployed on mainnet.** Upgrade authority on all five is the funder
`A3Mu…MrCK`, unburned and unmoved at slot 479231547.

---

## B. Proof re-check — HygieneCheck over all Verify modules

Method: `lake build` the full `Percolator` library (43 Verify modules,
~26,330 theorems). `HygieneCheck.lean` runs at build time and FAILS the build on
any `sorry`, any axiom outside `[propext, Classical.choice, Quot.sound]`, any
unconstrained existential, or a failed `auditRecordLinkage`. So a clean build IS
the check.

Status: **PASS.** `lake build` exit 0 — all targets plus `Percolator.EvilMatcher`;
0 errors, 0 `sorry` in the log. `HygieneCheck` itself built, and it FAILS the
build on any `sorry`, any axiom outside `[propext, Classical.choice, Quot.sound]`,
any unconstrained existential, or a failed `auditRecordLinkage` — so a clean build
is the audit passing. Re-elaborated in this container: `HygieneCheck`,
`Composition`, `Promises`, `ProofC_WindDownLiveness`, `CrossMarginWindDown`,
`PnlSolventOp12`, `PnlSolventOp13`, `ProofB_MarketIsolation`, `Liveness`,
`T10Rounding`, `ResolveToWithdrawBridge`, `HandlerFramesA/B/C`, `ProofA.*` (plus
the earlier-cached `Spec`, `Assumptions`, `T11InsuranceModule`). `Liveness` and
`T10Rounding` each need >15 GiB — OOM-killed until 31 GiB swap was added, then
passed. ~50 min wall (03:15→04:05 UTC) at ≤2 cores.

The author's own pipeline additionally runs 17/17 LiteSVM suites + 61/61
`cargo test --release` adversarial tests (`scripts/build-and-test.sh`); those were
not re-run here (the proof re-check + byte reproduction are the decisive links).

---

## C. What this closes (correcting REPIN8 §5b)

REPIN8 originally listed two "open, needs LiteSVM rehearsal" leads and one
structural gap. The Lean source at the deployed generation resolves them:

- **(2) cross-margin wind-down `ChainLegSum`** — NOT pending. Proven:
  `ProofC_WindDownLiveness` (`ChainMktSideRawSumInv`: `marketRawBasis = Σ leg
  rawBasis`, preserved across Op13) + `CrossMarginWindDown.crossMargin_winddown_
  joined_progress_and_termination` and `op13_clearDeadLeg_crossMargin_trailing_
  succeeds` — the cross-margin case with no single-market restriction.
- **(3) `atResolve` fronting / `insFronted`** — proven:
  `front_counter_exact_until_resolution_trace` + `ChainMktPotMutex`
  (`realizedPool = 0 ∨ insFronted = 0`) + `T10.compiled_creditMarketFromLoser_
  senior_repayment` (100%-senior repay, exact `insFronted + cumRepaid =
  cumFronted`).
- **Conservation** `C+I+R+F+B = V ≤ T` (`Spec.ChainDexConserved`) — proven
  preserved by all 21 live opcodes (`PnlSolvent*`), cross-margin included.
- **"bounty_not_claimable"** is a literal theorem (`Composition`), for two-market
  insurance receipts + idle portfolios under `UserNeverSigns` + `hUnique`.

So the headline keeper-race (REPIN8 §5b(1)) and the two "open" leads are all
model-closed against the exact deployed bytes. No accounting, conservation,
firewall, fronting, or wind-down capture path remains.

---

## D. Irreducible TCB — what no local build can discharge

The author's explicit trusted base (AUDIT_CORE §1.2), and the only places a
live mainnet break could still hide:

1. **`lean-svm` world model (`0bf03527`)** — Agave/sBPF runtime + SPL Token v1
   handler semantics are *assumed* to match real mainnet Agave. A divergence
   (syscall edge, CPI semantics, token behavior) between model and runtime is
   the single most plausible remaining avenue, and it is a Solana-runtime
   research problem, not a Percolator-accounting one.
2. **Compiler stages `Lower`/`Optimize`/ELF-encoding** — trusted even though
   `--certify` `validateProgramRefinement` binds shipped ELF = certified
   pre-peephole ELF with 0 unverified rewrites (observed on my compile).
3. **Crypto** — SHA-256 ≤512 B second-preimage (`hUnique`) + Ed25519
   unforgeability. Not attackable without breaking the primitives.
4. **Upgrade authority not burned** — the funder key can still upgrade the
   programs (W4 ELF↔model binding only becomes permanent once burned to `None`).
   Author's own key; out of scope for an attacker, and the liquidator/funder
   portfolios are out of scope per the bounty.

---

## E. Bottom line

The bytes running on mainnet are byte-identical to an independently-reproduced,
machine-checked artifact. There is no push-button capture and no open accounting
path; claiming the bounty would require breaking one of the stated TCB
assumptions (runtime-model faithfulness, the trusted compiler tail, or crypto) —
a formal-methods research problem with poor expected value, against a target
specifically hardened there. Reports / devnet / PoCs pay $0; only a live mainnet
break pays. **No capture is costed, planned, or signed. Nothing moves without a
costed plan + the operator's own signature.**

---

## F. Reproduce it

```bash
# toolchain (GitHub-hosted; *.lean-lang.org is blocked here)
curl -L -o lean.tar.zst \
  https://github.com/leanprover/lean4/releases/download/v4.36.0/lean-4.36.0-linux.tar.zst
tar --zstd -xf lean.tar.zst        # -> lean-4.36.0-linux/bin on PATH
git clone https://github.com/aeyakovenko/percolator-lean && cd percolator-lean
# A. byte reproduction
lake build lean-svm:lean-svm
LIB=.lake/packages/lean-svm/.lake/build/lib/lean
lake build Percolator.Program                 # (+ OracleAdapter RewardModule InsuranceModule OracleAmmMatcher)
LEAN_PATH="$LIB:.lake/build/lib/lean" .lake/packages/lean-svm/.lake/build/bin/lean-svm \
  build Percolator.Program Percolator.Program.entrypoint -o build/percolator.so --certify
sha256sum build/percolator.so                 # == b5c6ff8d…dc7ad14f == on-chain ProgramData[45:45+len]
# B. proof re-check (needs >15 GiB for Liveness/T10Rounding — add swap)
lake build                                     # HygieneCheck fails the build on any sorry / non-std axiom
```
