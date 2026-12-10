#!/usr/bin/env python3
"""Regenerate `backend/src/banks.rs` from the public NIP bank list.

KovaPay's `/v1/banks` answers 501 on the sandbox, so the withdraw screen needs a
local snapshot of every Nigerian bank (name + code). The backend merges this
snapshot into whatever the provider returns.

    python3 scripts/update_banks.py
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

SOURCE = "https://nigerianbanks.xyz/"
OUT = Path(__file__).resolve().parent.parent / "backend" / "src" / "banks.rs"

HEADER = '''//! Fallback list of Nigerian banks (name + NIP code).
//!
//! KovaPay's `/v1/banks` is live-only: on the sandbox it returns `501`, and the
//! provider can also be unavailable. The withdraw screen must still show every
//! bank, so the backend keeps this snapshot and merges in the provider list
//! whenever it succeeds. Regenerate with `scripts/update_banks.py`.

/// One bank: display name and NIP bank code.
pub struct BankRow {
    pub name: &'static str,
    pub code: &'static str,
}

pub const BANKS: &[BankRow] = &[
'''

FOOTER = '''];

/// The bundled list as `(name, code)` pairs, sorted by name.
pub fn all() -> Vec<(String, String)> {
    BANKS
        .iter()
        .map(|b| (b.name.to_string(), b.code.to_string()))
        .collect()
}

/// Name for a bank code, if the code is known.
pub fn name_for(code: &str) -> Option<&'static str> {
    BANKS.iter().find(|b| b.code == code).map(|b| b.name)
}
'''


def escape(value: str) -> str:
    return value.replace("\\", "\\\\").replace('"', '\\"')


def main() -> int:
    try:
        with urllib.request.urlopen(SOURCE, timeout=30) as response:
            payload = json.load(response)
    except Exception as error:  # noqa: BLE001 - surface any fetch problem
        print(f"could not read {SOURCE}: {error}", file=sys.stderr)
        return 1

    rows = sorted(
        {
            (str(item["name"]).strip(), str(item["code"]).strip())
            for item in payload
            if item.get("name") and item.get("code")
        },
        key=lambda row: row[0].lower(),
    )
    if not rows:
        print("the source returned no banks; keeping the current file", file=sys.stderr)
        return 1

    body = "".join(
        f'    BankRow {{ name: "{escape(name)}", code: "{escape(code)}" }},\n'
        for name, code in rows
    )
    OUT.write_text(HEADER + body + FOOTER, encoding="utf-8")
    print(f"wrote {len(rows)} banks to {OUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
