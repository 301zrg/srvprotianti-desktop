#!/usr/bin/env python3
"""Generate MDPro3 $whitelist lflist.whitelist.conf from 1103 lflist.conf + cards.cdb.

Deterministic zero-dependency generator (Python 3 stdlib only).
Updates manifest.json with whitelistBanlistSha256 when --update-manifest is passed.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sqlite3
import sys

DEFAULT_ENV_DIR = (
    pathlib.Path(__file__).resolve().parent.parent
    / "src-tauri"
    / "resources"
    / "environment"
    / "1103-201103-v7"
)


def parse_lflist(raw: str) -> tuple[list[str], dict[int, int]]:
    lines = raw.splitlines()
    entries: dict[int, int] = {}
    for line in lines:
        stripped = line.strip()
        if not stripped or stripped.startswith(("#", "!", "$")):
            continue
        parts = stripped.split()
        if len(parts) < 2:
            raise ValueError(f"Malformed lflist entry: {line!r}")
        card_id = int(parts[0])
        limit = int(parts[1])
        if card_id in entries:
            raise ValueError(f"Duplicate card id in source lflist.conf: {card_id}")
        entries[card_id] = limit
    return lines, entries


def read_card_ids(cdb_path: pathlib.Path) -> list[int]:
    with sqlite3.connect(cdb_path) as conn:
        rows = conn.execute("SELECT id FROM datas ORDER BY id ASC").fetchall()
    ids = [int(row[0]) for row in rows]
    if len(ids) != len(set(ids)):
        raise ValueError(f"Duplicate card ids found in {cdb_path}")
    return ids


def build_whitelist(lflist_text: str, card_ids: list[int]) -> tuple[str, int]:
    lines, existing = parse_lflist(lflist_text)
    card_id_set = set(card_ids)
    missing_from_cdb = sorted(cid for cid in existing if cid not in card_id_set)
    if missing_from_cdb:
        raise ValueError(
            f"lflist.conf references card ids missing from cards.cdb: {missing_from_cdb[:10]}"
        )

    output: list[str] = []
    inserted_whitelist = False
    for line in lines:
        stripped = line.strip()
        if stripped.lower() == "$whitelist":
            continue
        output.append(line)
        if not inserted_whitelist and stripped.startswith("!"):
            output.append("$whitelist")
            inserted_whitelist = True

    if not inserted_whitelist:
        raise ValueError("Source lflist.conf has no '!...' banlist header")

    unlimited = [cid for cid in card_ids if cid not in existing]
    output.append("#unlimited")
    for cid in unlimited:
        output.append(f"{cid} 3")

    covered = len(existing) + len(unlimited)
    if covered != len(card_ids):
        raise ValueError(
            f"Whitelist coverage mismatch: covered={covered}, expected={len(card_ids)}"
        )

    return "\n".join(output) + "\n", covered


def verify_whitelist(content: str, expected_ids: list[int]) -> None:
    lines = content.splitlines()
    if "$whitelist" not in [line.strip().lower() for line in lines]:
        raise ValueError("Generated whitelist is missing $whitelist directive")
    seen: set[int] = set()
    for line in lines:
        stripped = line.strip()
        if not stripped or stripped.startswith(("#", "!", "$")):
            continue
        parts = stripped.split()
        cid = int(parts[0])
        limit = int(parts[1])
        if limit not in (0, 1, 2, 3):
            raise ValueError(f"Unexpected limit value for {cid}: {limit}")
        if cid in seen:
            raise ValueError(f"Duplicate card id in generated whitelist: {cid}")
        seen.add(cid)
    if seen != set(expected_ids):
        raise ValueError(
            f"Generated whitelist ID set mismatch: got {len(seen)}, expected {len(expected_ids)}"
        )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--env-dir",
        type=pathlib.Path,
        default=DEFAULT_ENV_DIR,
        help="Path to environment revision directory",
    )
    parser.add_argument(
        "--update-manifest",
        action="store_true",
        help="Write whitelistBanlistSha256 into manifest.json",
    )
    args = parser.parse_args()

    env_dir: pathlib.Path = args.env_dir
    lflist_path = env_dir / "lflist.conf"
    cdb_path = env_dir / "zh-CN" / "cards.cdb"
    out_path = env_dir / "lflist.whitelist.conf"
    manifest_path = env_dir / "manifest.json"

    lflist_text = lflist_path.read_text(encoding="utf-8-sig")
    card_ids = read_card_ids(cdb_path)
    whitelist_text, covered = build_whitelist(lflist_text, card_ids)
    verify_whitelist(whitelist_text, card_ids)

    payload = whitelist_text.encode("utf-8")
    out_path.write_bytes(payload)
    digest = hashlib.sha256(payload).hexdigest()

    if args.update_manifest and manifest_path.exists():
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        manifest["whitelistBanlistSha256"] = digest
        manifest_path.write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )

    print(
        f"Generated {out_path} ({len(payload)} bytes, {covered} cards, sha256={digest})"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
