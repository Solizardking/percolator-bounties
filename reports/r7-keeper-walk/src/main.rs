// Phase-2 bounded keeper-walk. Read-only rehearsal: drive the deployed c1edaff
// bytes over the live R7 snapshot inside litesvm — crash BTC / pump ETH feeds,
// crank both oracles each slot (mark clamps toward target), refresh the cross &
// LP legs, assert 5-bucket conservation every step. Any break => capture lead.
use base64::Engine;
use core::str::FromStr;
use litesvm::LiteSVM;
use serde_json::Value;
use solana_account::Account;
use solana_address::Address;
use solana_clock::Clock;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;

const ELF_PROGS: &[(&str, &str)] = &[
    ("percolator.so", "HYFrkpedXyt3sbUVx1BRaN8NifWyRtJR2u7DBJFxphFn"),
    ("oracle_adapter.so", "DDBZLhYyyxXsPGnTZXk8ncvY5ePk2zRXb9NpzdWSYMuU"),
    ("reward_module.so", "FZvzefaXuLqXgZnWABdshXudXosZi1W8T4U1AEnmDRXV"),
    ("insurance_module.so", "8sBbYVTLMaxKKo4BRiWQGkeyVoVoZU5ynDkpFcre7qpB"),
    ("oracle_amm_matcher.so", "C1sXGX9ud6n21sxGkYqxxVSamHZ6PZpa3bbbKHj8cHNB"),
];
const CORE: &str = "HYFrkpedXyt3sbUVx1BRaN8NifWyRtJR2u7DBJFxphFn";
const ADAPTER: &str = "DDBZLhYyyxXsPGnTZXk8ncvY5ePk2zRXb9NpzdWSYMuU";
const DEX: &str = "7cBysoTzDtFJjkPqnkwVXQ1ud1ZRrFbzw1uBdXwpoR2p";
const VAULT: &str = "GEDzjc5ykyYkR5G3jVEFpkxV8o64UJ7EF7CE9Goi5Vdg";
const BTC_MKT: &str = "HprPdtPaADApABCWxPAXmMZJXAjeBPQuRbnNVSMy2MxP";
const ETH_MKT: &str = "A2HrP93uQvwydFFdb1u77CZE3thgN2zn76zpjcp8B8sP";
const BTC_CFG: &str = "8ihxwFyW4QGtX2H9d1zrUwjMXw9FzYCz5reqk2eUU2AN";
const ETH_CFG: &str = "GKiBD4ecYvpte5gkmLGg6qbist18Kcha34YvGe3qvL1k";
const BTC_OAUTH: &str = "H2buCfKmNEx8uVcu4R6vccEuFU8bpeDiR9THMPzKZxP";
const ETH_OAUTH: &str = "9QS1cZNsecNtZqGAhW1qnT4Ry66MSDrSmLD4nM9oSPgM";
const BTC_FEED: &str = "GJ2bfPSgXcEBWMfuFXicboWqWf75Xy4dESX36ojBciNV";
const ETH_FEED: &str = "6YhCw6hZwkQQ22MtYeXn7zLwGRKqM1AUCTLkSiMpuuA9";
const CROSS: &str = "BeHkvUQNpmdqvWvjwShQaybCxjFemr8agrUJMSWhrb2J";
const LP: &str = "ConjRXr13213PgQepssWAxWo22KGCvLroo2g93Cu3yiV";

const GPA_FILES: &[&str] = &["core", "insurance_module", "matcher", "adapter", "reward"];
const EXTERNAL_ADDRS: &[&str] = &[VAULT, "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v", BTC_FEED, ETH_FEED];

fn pk(s: &str) -> Address { Address::from_str(s).unwrap() }
fn b64(s: &str) -> Vec<u8> { base64::engine::general_purpose::STANDARD.decode(s).unwrap() }
fn u64le(d: &[u8], o: usize) -> u64 { u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }
fn i64le(d: &[u8], o: usize) -> i64 { i64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }
fn mk_account(a: &Value) -> Account {
    Account {
        data: b64(a["data"][0].as_str().unwrap()),
        owner: pk(a["owner"].as_str().unwrap()),
        lamports: a["lamports"].as_u64().unwrap(),
        executable: a["executable"].as_bool().unwrap_or(false),
        rent_epoch: a["rentEpoch"].as_u64().unwrap_or(0),
    }
}

fn import(svm: &mut LiteSVM, dir: &str) {
    for name in GPA_FILES {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/{name}.json")).unwrap()).unwrap();
        for e in v["result"].as_array().unwrap() {
            svm.set_account(pk(e["pubkey"].as_str().unwrap()), mk_account(&e["account"])).unwrap();
        }
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(format!("{dir}/externals.json")).unwrap()).unwrap();
    for (i, val) in v["result"]["value"].as_array().unwrap().iter().enumerate() {
        if !val.is_null() { svm.set_account(pk(EXTERNAL_ADDRS[i]), mk_account(val)).unwrap(); }
    }
}

// Dex 5-bucket conservation snapshot.
fn dex_snap(svm: &LiteSVM) -> (u64, u64, u64, u64, u64, u64, u64) {
    let d = svm.get_account(&pk(DEX)).unwrap().data;
    let t = u64le(&svm.get_account(&pk(VAULT)).unwrap().data, 64);
    (u64le(&d, 88), u64le(&d, 96), u64le(&d, 104), u64le(&d, 112), u64le(&d, 120), u64le(&d, 128), t)
}
fn mkt_snap(svm: &LiteSVM, m: &str) -> (u8, u64, u64, u64, u64, u64, u64) {
    let d = svm.get_account(&pk(m)).unwrap().data;
    // status@4, markPrice@80, insurance@184, insFronted@360, buffer@400, oiLong@208, oiShort@216
    (d[4], u64le(&d, 80), u64le(&d, 184), u64le(&d, 360), u64le(&d, 400), u64le(&d, 208), u64le(&d, 216))
}

// Point a Pyth feed at `price` (keep expo), conf = 1bps, publishTime = now, postedSlot = cur.
fn set_feed(svm: &mut LiteSVM, feed: &str, price: i64, now_ts: i64, slot: u64) {
    let mut a = svm.get_account(&pk(feed)).unwrap();
    a.data[73..81].copy_from_slice(&price.to_le_bytes()); // price i64
    let conf = (price / 10_000).max(1) as u64;
    a.data[81..89].copy_from_slice(&conf.to_le_bytes()); // conf u64 (1 bps)
    a.data[93..101].copy_from_slice(&now_ts.to_le_bytes()); // publishTime i64
    a.data[125..133].copy_from_slice(&slot.to_le_bytes()); // postedSlot u64 (<= curSlot)
    svm.set_account(pk(feed), a).unwrap();
}

fn send(svm: &mut LiteSVM, ix: Instruction, payer: &Keypair, verbose: bool) -> bool {
    svm.expire_blockhash();
    let bh = svm.latest_blockhash();
    let msg = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[payer], msg, bh);
    match svm.send_transaction(tx) {
        Ok(m) => { if verbose { for l in m.logs.iter() { println!("    {l}"); } } true }
        Err(e) => {
            println!("    TX ERR: {:?}", e.err);
            for l in e.meta.logs.iter() { println!("    {l}"); }
            false
        }
    }
}

fn crank(svm: &mut LiteSVM, cfg: &str, mkt: &str, feed: &str, oauth: &str, payer: &Keypair, v: bool) -> bool {
    let ix = Instruction {
        program_id: pk(ADAPTER),
        accounts: vec![
            AccountMeta::new(pk(cfg), false),
            AccountMeta::new(pk(mkt), false),
            AccountMeta::new_readonly(pk(feed), false),
            AccountMeta::new_readonly(pk(oauth), false),
            AccountMeta::new_readonly(pk(CORE), false),
        ],
        data: vec![1u8], // ADAPTER_IX.Crank
    };
    send(svm, ix, payer, v)
}
fn refresh(svm: &mut LiteSVM, mkt: &str, pfl: &str, payer: &Keypair, v: bool) -> bool {
    let ix = Instruction {
        program_id: pk(CORE),
        accounts: vec![
            AccountMeta::new(pk(DEX), false),
            AccountMeta::new(pk(mkt), false),
            AccountMeta::new(pk(pfl), false),
        ],
        data: vec![10u8, 0u8], // RefreshLeg, optFlag 0
    };
    send(svm, ix, payer, v)
}

fn main() {
    let elfdir = std::env::var("ELF_DIR").unwrap_or_else(|_| "/home/user/perc-r7-hunt/elf".into());
    let statedir = std::env::var("STATE_DIR").unwrap_or_else(|_| "/home/user/perc-r7-hunt/state".into());
    let slots: u64 = std::env::var("WALK_SLOTS").ok().and_then(|s| s.parse().ok()).unwrap_or(800);
    let mut svm = LiteSVM::new();
    for (f, id) in ELF_PROGS {
        svm.add_program(pk(id), &std::fs::read(format!("{elfdir}/{f}")).unwrap()).expect("elf");
    }
    import(&mut svm, &statedir);
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 100_000_000_000).unwrap();

    let (vb0, c0, i0, r0, f0, b0, t0) = dex_snap(&svm);
    println!("start: V={vb0} C={c0} I={i0} R={r0} F={f0} B={b0} T={t0} cons={}", vb0 == c0 + i0 + r0 + f0 + b0);

    // current feed prices
    let btc_p0 = i64le(&svm.get_account(&pk(BTC_FEED)).unwrap().data, 73);
    let eth_p0 = i64le(&svm.get_account(&pk(ETH_FEED)).unwrap().data, 73);
    // targets (pct of current). Default adverse-to-cross: BTC 60% (-40%), ETH 160% (+60%).
    // Flip via env (BTC_PCT=160 ETH_PCT=60) to drive the LP counterparty underwater instead.
    let btc_pct: i64 = std::env::var("BTC_PCT").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    let eth_pct: i64 = std::env::var("ETH_PCT").ok().and_then(|s| s.parse().ok()).unwrap_or(160);
    let btc_t = btc_p0 * btc_pct / 100;
    let eth_t = eth_p0 * eth_pct / 100;
    println!("feeds: BTC {btc_p0}->{btc_t}  ETH {eth_p0}->{eth_t}  (mark clamps toward these each slot)");

    // Core UpdateOracle guards curSlot > mkt.lastOracleSlot (err 126 oracleSameSlot). The imported
    // markets carry the real mainnet lastOracleSlot (@88), so start the clock strictly above both.
    let btc_last = u64le(&svm.get_account(&pk(BTC_MKT)).unwrap().data, 88);
    let eth_last = u64le(&svm.get_account(&pk(ETH_MKT)).unwrap().data, 88);
    let mut clock = svm.get_sysvar::<Clock>();
    let base_slot = btc_last.max(eth_last).max(clock.slot) + 2;
    let mut ts = clock.unix_timestamp.max(1) + 2;
    println!("clock: base_slot={base_slot} (btc_last={btc_last} eth_last={eth_last})  ts0={ts}");

    let bbuf0 = mkt_snap(&svm, BTC_MKT).4;
    let ebuf0 = mkt_snap(&svm, ETH_MKT).4;
    let mut worst_cons_diff: i128 = 0;
    let mut first_baddebt = true;
    let mut first_winddown = true;
    let mut rfail = 0u64;
    for step in 0..slots {
        let slot = base_slot + step * 2; // +2/step => never consecutive => full maxMoveBps (no half-step)
        ts += 2;
        // warp first (it may reset unix_timestamp), then pin slot+ts via set_sysvar so our values win.
        svm.warp_to_slot(slot);
        clock.slot = slot;
        clock.unix_timestamp = ts;
        svm.set_sysvar::<Clock>(&clock);
        let verbose = step == 0;
        if verbose { println!("--- step 0 (verbose) ---  slot={slot} ts={ts}"); }

        set_feed(&mut svm, BTC_FEED, btc_t, ts, slot);
        set_feed(&mut svm, ETH_FEED, eth_t, ts, slot);
        if verbose { println!("  crank BTC:"); }
        crank(&mut svm, BTC_CFG, BTC_MKT, BTC_FEED, BTC_OAUTH, &payer, verbose);
        if verbose { println!("  crank ETH:"); }
        crank(&mut svm, ETH_CFG, ETH_MKT, ETH_FEED, ETH_OAUTH, &payer, verbose);
        if verbose { println!("  refresh cross BTC leg:"); }
        if !refresh(&mut svm, BTC_MKT, CROSS, &payer, verbose) { rfail += 1; }
        if verbose { println!("  refresh cross ETH leg:"); }
        if !refresh(&mut svm, ETH_MKT, CROSS, &payer, verbose) { rfail += 1; }
        if !refresh(&mut svm, BTC_MKT, LP, &payer, false) { rfail += 1; }
        if !refresh(&mut svm, ETH_MKT, LP, &payer, false) { rfail += 1; }

        let (vb, c, i, r, f, b, t) = dex_snap(&svm);
        let sum = (c as i128) + (i as i128) + (r as i128) + (f as i128) + (b as i128);
        let diff = (vb as i128) - sum;
        if diff.abs() > worst_cons_diff.abs() { worst_cons_diff = diff; }
        let (bs, bmark, bins, bfr, bbuf, _, _) = mkt_snap(&svm, BTC_MKT);
        let (es, emark, eins, efr, ebuf, _, _) = mkt_snap(&svm, ETH_MKT);

        // anomaly / milestone detection
        if diff != 0 {
            println!("*** CONSERVATION BREAK step {step}: V={vb} sum={sum} diff={diff} ***");
            println!("    C={c} I={i} R={r} F={f} B={b} T_actual={t}");
            break;
        }
        if (vb as i128) > (t as i128) {
            println!("*** INSOLVENCY step {step}: V={vb} > T_actual={t} (vault claims more than it holds) ***");
            break;
        }
        if first_baddebt && (bbuf < bbuf0 || ebuf < ebuf0 || bfr > 0 || efr > 0) {
            println!("[step {step}] >>> bad-debt/fronting: BTC buf {bbuf0}->{bbuf} insF={bfr} | ETH buf {ebuf0}->{ebuf} insF={efr}");
            first_baddebt = false;
        }
        if first_winddown && (bs != 0 || es != 0) {
            println!("[step {step}] >>> market status flip: BTC st={bs} ETH st={es} (0=ACTIVE,1=WINDDOWN,2=TERMINATED)");
            first_winddown = false;
        }
        if step % 100 == 0 || step == slots - 1 {
            println!("[step {step:>4}] BTCmark={bmark} ETHmark={emark} | V={vb} C={c} I={i} R={r} F={f} B={b} | BTC(st{bs} buf{bbuf} insF{bfr} ins{bins}) ETH(st{es} buf{ebuf} insF{efr} ins{eins}) rfail={rfail} cons=OK");
        }
    }
    let (vb, c, i, r, f, b, t) = dex_snap(&svm);
    println!("END: V={vb} C={c} I={i} R={r} F={f} B={b} T={t}  cons={}  V<=T={}", vb == c + i + r + f + b, vb <= t);
    println!("worst |V-sum| over walk = {worst_cons_diff}  (0 == conservation never broke)");
}
