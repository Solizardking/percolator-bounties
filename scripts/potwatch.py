#!/usr/bin/env python3
"""Read-only pot watch for the Crust Percolator hunt treasury.

Queries a PUBLIC Solana RPC for an account's SOL balance and reports whether the
reserve is at or above the expected floor. It signs nothing, holds no key, and
sends no transaction: `getBalance` is a public read. The treasury address and the
RPC URL come from non-secret CI variables; never pass a URL with an embedded key.

Exit 0 if the balance is at or above --min-sol, 1 otherwise, 2 on a usage or RPC
error. Prints a one-line JSON record for the Actions log.

  python3 scripts/potwatch.py --address <PUBKEY> --min-sol 0.1 \
      --rpc https://api.mainnet-beta.solana.com
"""
import argparse
import json
import sys
import urllib.error
import urllib.request

ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
LAMPORTS_PER_SOL = 1_000_000_000


def is_pubkey(value):
    if type(value) is not str or not 32 <= len(value) <= 44:
        return False
    n = 0
    for c in value:
        if c not in ALPHABET:
            return False
        n = n * 58 + ALPHABET.index(c)
    leading = len(value) - len(value.lstrip("1"))
    return leading + (n.bit_length() + 7) // 8 == 32


def get_balance(rpc, address, timeout):
    if not rpc.startswith("https://"):
        raise ValueError("RPC URL must be https")
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "getBalance",
                       "params": [address]}).encode()
    req = urllib.request.Request(rpc, data=body, method="POST",
                                 headers={"content-type": "application/json",
                                          "user-agent": "crust-perc-potwatch/1"})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        payload = json.loads(resp.read(65536))
    if "error" in payload:
        raise ValueError("RPC error: " + json.dumps(payload["error"])[:200])
    return int(payload["result"]["value"])


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--address", required=True, help="treasury public key (base58)")
    p.add_argument("--rpc", default="https://api.mainnet-beta.solana.com")
    p.add_argument("--min-sol", type=float, default=0.1)
    p.add_argument("--timeout", type=float, default=15.0)
    a = p.parse_args()
    if not is_pubkey(a.address):
        p.exit(2, "pot watch: not a valid public key\n")
    try:
        lamports = get_balance(a.rpc, a.address, a.timeout)
    except (urllib.error.URLError, ValueError, KeyError, TimeoutError) as e:
        p.exit(2, f"pot watch: read failed: {str(e)[:200]}\n")
    floor = round(a.min_sol * LAMPORTS_PER_SOL)
    ok = lamports >= floor
    print(json.dumps({"address": a.address, "lamports": lamports,
                      "sol": lamports / LAMPORTS_PER_SOL, "min_sol": a.min_sol,
                      "at_or_above_floor": ok, "signed": False, "broadcast": False}))
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
