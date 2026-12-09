# r7-keeper-walk — LiteSVM differential harness (Round 7, c1edaff)

Loads the five **deployed mainnet ELFs** into a real Agave-family runtime
(`litesvm`), imports a **live account snapshot**, drives the two permissionless
keeper ops (oracle crank + RefreshLeg) over a mark walk, and asserts the
5-bucket conservation invariant at every step. Read-only rehearsal — no mainnet
transaction, no signing. Full write-up: [`../VERIFY9-R7.md`](../VERIFY9-R7.md).

## Invariant checked each step
`V(@88) == C(@96)+I(@104)+R(@112)+F(@120)+B(@128)` in the Dex header, each
bucket ≥ 0, and `V ≤ T_actual` (real SPL vault token amount @64). The run prints
`worst |V-sum|` at the end — `0` means conservation never broke.

## Run
```bash
cargo build --release
ELF_DIR=../elf STATE_DIR=../state WALK_SLOTS=1200 ./target/release/perc_harness
# BTC_PCT / ETH_PCT (pct of current feed price) pick the move:
#   default 60/160  = BTC -40% / ETH +60%  (adverse to the long-BTC/short-ETH cross)
#   160/60          = BTC +60% / ETH -40%  (drives the LP counterparty)
```
Env: `ELF_DIR` (default `/home/user/perc-r7-hunt/elf`), `STATE_DIR`
(default `/home/user/perc-r7-hunt/state`), `WALK_SLOTS` (default 800).

## Regenerating the ELF + state inputs (not committed — live reads)
The `elf/` and `state/` inputs are byte-exact live reads, regenerable from
chain; they are deliberately not committed.

- **ELFs** (`elf/<prog>.so`): read each program's ProgramData account, take
  `data[45 : 45+len]` (remainder must be all-zero), per REPIN9 §1. Program ids:
  core `HYFrkpedXyt3sbUVx1BRaN8NifWyRtJR2u7DBJFxphFn`,
  adapter `DDBZLhYyyxXsPGnTZXk8ncvY5ePk2zRXb9NpzdWSYMuU`,
  reward `FZvzefaXuLqXgZnWABdshXudXosZi1W8T4U1AEnmDRXV`,
  insurance `8sBbYVTLMaxKKo4BRiWQGkeyVoVoZU5ynDkpFcre7qpB`,
  matcher `C1sXGX9ud6n21sxGkYqxxVSamHZ6PZpa3bbbKHj8cHNB`.
- **State** (`state/<name>.json`): `getProgramAccounts` for each of the five
  program ids (`core/insurance_module/matcher/adapter/reward.json`, raw JSON-RPC
  `{"result":[{pubkey,account},…]}`), plus `getMultipleAccounts` for the
  externals (`externals.json`, `{"result":{"value":[…]}}`) in this order:
  SPL vault `GEDzjc5ykyYkR5G3jVEFpkxV8o64UJ7EF7CE9Goi5Vdg`,
  USDC mint `EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v`,
  BTC feed `GJ2bfPSgXcEBWMfuFXicboWqWf75Xy4dESX36ojBciNV`,
  ETH feed `6YhCw6hZwkQQ22MtYeXn7zLwGRKqM1AUCTLkSiMpuuA9`.
  All account `data` is base64 (`encoding: base64`).

## Key addresses driven
dex `7cBysoTzDtFJjkPqnkwVXQ1ud1ZRrFbzw1uBdXwpoR2p`,
BTC market `HprPdtPaADApABCWxPAXmMZJXAjeBPQuRbnNVSMy2MxP` (cfg
`8ihxwFyW4QGtX2H9d1zrUwjMXw9FzYCz5reqk2eUU2AN`, oracleAuth
`H2buCfKmNEx8uVcu4R6vccEuFU8bpeDiR9THMPzKZxP`),
ETH market `A2HrP93uQvwydFFdb1u77CZE3thgN2zn76zpjcp8B8sP` (cfg
`GKiBD4ecYvpte5gkmLGg6qbist18Kcha34YvGe3qvL1k`, oracleAuth
`9QS1cZNsecNtZqGAhW1qnT4Ry66MSDrSmLD4nM9oSPgM`),
cross portfolio `BeHkvUQNpmdqvWvjwShQaybCxjFemr8agrUJMSWhrb2J`,
LP portfolio `ConjRXr13213PgQepssWAxWo22KGCvLroo2g93Cu3yiV`.

## Result (see logs/)
Both directions, 1200 steps each: `worst |V-sum| = 0`, `V ≤ T_actual` throughout,
buffer untouched. The adverse run exercises insurance fronting to the immutable
`maxFrontBps` (~50%) cap, then `bankruptMark` → refresh rejected with error 107
(`insufficientMargin`) — the permissionless path refusing to over-settle, not a
conservation break. No capture on this surface.
