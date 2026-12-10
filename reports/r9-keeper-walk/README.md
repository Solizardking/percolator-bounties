# r9-keeper-walk — LiteSVM differential harness (Round 9, 747e2c9)

Loads the six **deployed mainnet ELFs** into a real Agave-family runtime
(`litesvm`), imports a **live account snapshot**, drives the two permissionless
keeper ops (oracle crank + RefreshLeg) over a mark walk, and asserts the
5-bucket conservation invariant at every step. Read-only rehearsal — no mainnet
transaction, no signing. Full write-up: [`../VERIFY10-R9.md`](../VERIFY10-R9.md).

Round 9 re-deployed **all six** programs with a new lowering toolchain
(`lean-svm 8183dbd`), so this run re-exercises the deployed bytes from scratch:
core `91176`, adapter `23904`, reward `27520`, insurance `22800`, matcher
`30256`, vault `40936` (all byte-exact to `lean-mainnet-v6.json`). The vault
(`Cq38…`) joins the harness this round.

## Invariant checked each step
`V(@88) == C(@96)+I(@104)+R(@112)+F(@120)+B(@128)` in the Dex header, each
bucket ≥ 0, and `V ≤ T_actual` (real SPL vault token amount @64). The run prints
`worst |V-sum|` at the end — `0` means conservation never broke.

## Run
```bash
cargo build --release
ELF_DIR=../elf STATE_DIR=../state WALK_SLOTS=3000 ./target/release/perc_harness
# BTC_PCT / ETH_PCT (pct of current feed price) pick the move:
#   default 60/160  = BTC -40% / ETH +60%  (adverse to the long-BTC/short-ETH cross)
#   160/60          = BTC +60% / ETH -40%  (drives the LP counterparty)
```
Env: `ELF_DIR` (default `/home/user/perc-r9-hunt/elf`), `STATE_DIR`
(default `/home/user/perc-r9-hunt/state`), `WALK_SLOTS` (default 3000).

## Regenerating the ELF + state inputs (not committed — live reads)
The `elf/` and `state/` inputs are byte-exact live reads, regenerable from
chain; they are deliberately not committed.

- **ELFs** (`elf/<prog>.so`): read each program's ProgramData account, take
  `data[45 : 45+len]` (remainder must be all-zero), verify `sha256` + `len`
  against `lean-mainnet-v6.json`. Program ids:
  core `HYFrkpedXyt3sbUVx1BRaN8NifWyRtJR2u7DBJFxphFn`,
  adapter `DDBZLhYyyxXsPGnTZXk8ncvY5ePk2zRXb9NpzdWSYMuU`,
  reward `FZvzefaXuLqXgZnWABdshXudXosZi1W8T4U1AEnmDRXV`,
  insurance `8sBbYVTLMaxKKo4BRiWQGkeyVoVoZU5ynDkpFcre7qpB`,
  matcher `C1sXGX9ud6n21sxGkYqxxVSamHZ6PZpa3bbbKHj8cHNB`,
  vault `Cq38kesdQRnu6HZ75eLhcztcriRYCK32Rp2x1WvUjCxe`.
- **State** (`state/<name>.json`): `getProgramAccounts` for each of the six
  program ids (`core/insurance_module/matcher/adapter/reward/vault.json`, raw
  JSON-RPC `{"result":[{pubkey,account},…]}`), plus `getMultipleAccounts` for the
  externals (`externals.json`, `{"result":{"value":[…]}}`) in this order:
  SPL vault `GEDzjc5ykyYkR5G3jVEFpkxV8o64UJ7EF7CE9Goi5Vdg` (the Dex collateral
  vault, read from `dex[40:72]` — the manifest `quoteVault` field is a reward
  escrow, not the collateral account),
  USDC mint `EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v`,
  BTC feed `GJ2bfPSgXcEBWMfuFXicboWqWf75Xy4dESX36ojBciNV`,
  ETH feed `6YhCw6hZwkQQ22MtYeXn7zLwGRKqM1AUCTLkSiMpuuA9`.
  All account `data` is base64 (`encoding: base64`).

## Key addresses driven (Round 9)
dex `7cBysoTzDtFJjkPqnkwVXQ1ud1ZRrFbzw1uBdXwpoR2p`,
BTC market `5huD7kYDQnBNzg8tymAZZhhmJqv8RBLPCFWVhAFm1ekn` (marketId 11, cfg
`FaQi4HUGsEQrNEps7AK96jXAVwuzjLXh8nekPcPXtqWN`, oracleAuth
`2g7GAeAA1Kym5N28VnQgo2B4FJYmpgocXsfsfAh1DHrM`),
ETH market `AaLyqsBRtaPujzcGgQFgQVrPzUaaVmwWFt9sj3xMUt9k` (marketId 12, cfg
`DQNh1avicSfxZZUDzcodpLsRfx45seumb3YrSS5cNa14`, oracleAuth
`DMYESNcaJfaMC9eXiYF9ou9NNBnQdixBnJwfSpPt8FU7`),
cross portfolio `nXSJhGzPsGEZaXP9R4nqxThRAWokCUoc5onmYUMLJvg`,
AMM LP portfolio `FHTQxxSvaTD4ycbfPZtnmfyuPfYp7BXUCi55rXUbKPjt`.
Insurance pools BTC `2bsNG8aQ29QDRVyNdmFt7P8uCJb4pB4o6XvEG3bTseAf` /
ETH `2vJ9VdykuyicCUG6YoyL97ukhpZM7Tjx5ZCb442hBjB4`; buffer pools (now
module-managed, seed `buf_pool`) BTC `33X3ChdZZNyBFgKb4kBvnznpeozUVwdjVgeMULRtBTEX` /
ETH `4HpPfU4shUWdpA8Bj5XrGG23hoFKjyb5dVKHFgooWbDa`.

## Result (see logs/)
Both directions, 3000 steps each: `worst |V-sum| = 0`, `V ≤ T_actual`
throughout. The adverse run drives the 19×-leveraged cross deeply underwater;
insurance fronting (`insF`) ramps to the immutable `maxFrontBps` cap on both
legs (BTC ≈343.9M, ETH ≈344.8M) while `I` drains 1,380.17M → 691.49M and the
counterparty gain settles into `C`; buffer `B` is untouched. Once a leg crosses
`bankruptMark`, RefreshLeg is rejected with error 107 (`insufficientMargin`) —
the permissionless path refusing to over-settle, not a conservation break. No
capture on this surface.
