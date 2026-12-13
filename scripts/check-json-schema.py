#!/usr/bin/env python3
"""Validate `infors --json` against `$defs.output` in the bundled schema.json.

Usage: python3 scripts/check-json-schema.py path/to/infors

CI runs this after `cargo build` so schema.json cannot drift from the binary's
actual output. The Rust integration suite checks the key set; this script adds
full JSON Schema type validation via the `jsonschema` package.
"""

import json
import pathlib
import subprocess
import sys


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__.strip().splitlines()[2], file=sys.stderr)
        return 2

    try:
        from jsonschema import Draft202012Validator
    except ImportError:
        print(
            "jsonschema is required: python3 -m pip install jsonschema",
            file=sys.stderr,
        )
        return 2

    root = pathlib.Path(__file__).resolve().parent.parent
    schema = json.loads((root / "schema.json").read_text(encoding="utf-8"))
    if "output" not in schema.get("$defs", {}):
        print("schema.json has no $defs.output", file=sys.stderr)
        return 1

    completed = subprocess.run(
        [sys.argv[1], "--no-config", "--json", "--no-cache"],
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        print(completed.stderr, file=sys.stderr)
        return completed.returncode

    instance = json.loads(completed.stdout)
    validator = Draft202012Validator(
        {
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$defs": schema["$defs"],
            "$ref": "#/$defs/output",
        }
    )
    errors = sorted(validator.iter_errors(instance), key=lambda err: list(err.path))
    if errors:
        for error in errors:
            location = ".".join(str(part) for part in error.path) or "<root>"
            print(f"{location}: {error.message}", file=sys.stderr)
        return 1

    print(f"infors --json matches $defs.output ({len(instance)} keys)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
