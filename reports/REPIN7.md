# REPIN7 — sentinel pin set re-baseline (legacy matcher pin dropped)

Date: 2026-11-29 ~20:48–20:50 EST (dev approved in chat: "Sounds good")

## Why

toly's cleanup commit 6a7885fd (percolator-cli) closed the retired PropAMM
matcher program GVN3LTDVGRstkxSYzg2Jw8YoguyvgHBTpewK8mEwBBtp on mainnet
(+0.204 SOL recovered). The sentinel's legacy "matcher" pin pointed at that
program's ProgramData account (deploy slot 475,000,389). With the account
closed, every tick read `matcher:MOVED->null` and `pinsOk=false` permanently —
masking any real move on that line. The fill path never used the legacy
program; the live matcher is the OracleAmm newMatcher pin (D9P5…, PD slot
475,418,910, sha 79726732…), which read ok throughout.

## Change (repo/scripts/_hunt-r4-sentinel.ts only)

- Removed the `matcher` entry from the PIN tripwire array.
- PIN_LABEL: `core@475497147:61760d52,reward@475000375,adapter@475000360,newMatcher@475418910:79726732`
- In-code comment records the reason. Nothing else changed: no mode, trigger,
  ctx, or threshold edits. The stale MATCHER_CTX constant was NOT touched
  (reconcile separately before any trigger arming).

## Verification (live, 2026-11-30T01:49Z)

- Sentinel restarted via sentinel-stop.sh + sentinel-start.sh (pid 11218).
- Start line carries the new pin label, mode=monitor-until-feed-params.
- sentinel-state.json: triggerDisabled true, halt null, heartbeat fresh.
- lastTick slot 475,582,827: **pinsOk=true**, pins `core:ok,reward:ok,adapter:ok,newMatcher:ok`.
- Monitor ticks logging pinsOk=true; sends remain hard-blocked.
