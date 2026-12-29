#!/usr/bin/env python3
"""Public entry point for Blood build/codegen automation."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from logic import embed


def main() -> int:
    parser = argparse.ArgumentParser(description="Blood build helpers for terminal-jarvis")
    sub = parser.add_subparsers(dest="command", required=True)

    embed_cmd = sub.add_parser("embed", help="Generate embedded Blood data modules")
    embed_cmd.add_argument("--check", action="store_true", help="Verify generated files are up to date")
    embed_cmd.add_argument("--distribution", default="", help="Optional stamped distribution channel")

    args = parser.parse_args()
    if args.command == "embed":
        root = Path(__file__).resolve().parents[3]
        return embed.run(root, check=args.check, distribution=args.distribution)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
