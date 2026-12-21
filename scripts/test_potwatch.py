"""Offline tests for the pot-watch reader. No network; get_balance is monkeypatched."""
import unittest

import potwatch


class PubkeyTests(unittest.TestCase):
    def test_accepts_known_system_addresses(self):
        for a in ("11111111111111111111111111111111",
                  "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
                  "8cHzQHUS2s2h8TzCmfqPKYiM4dSt4roa3n7MyRLApump"):
            self.assertTrue(potwatch.is_pubkey(a), a)

    def test_rejects_bad(self):
        for a in ("", "0" * 44, "l" * 44, "too-short", "I" * 43, 123):
            self.assertFalse(potwatch.is_pubkey(a), repr(a))


class RpcGuardTests(unittest.TestCase):
    def test_http_rejected(self):
        with self.assertRaises(ValueError):
            potwatch.get_balance("http://api.mainnet-beta.solana.com", "x", 1)


if __name__ == "__main__":
    unittest.main()
