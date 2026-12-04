"""Compare four genesis SCCP profiles, their active selection and four changed profile vectors."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rlib", type=Path, required=True)
    parser.add_argument("--kamotsu", type=Path, required=True)
    args = parser.parse_args()
    lib = args.rlib.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="sccp-profiles-") as temp:
        root = Path(temp).resolve()
        rust = root / "oracle"
        subprocess.run(["rustc", "--edition=2024", HERE / "reference.rs",
                        "--extern", f"iroha_sccp={lib}", "-L", f"dependency={lib.parent}",
                        "-o", rust], check=True)
        subprocess.run([rust, root], check=True)
        (root / "src").mkdir()
        shutil.copy(HERE / "driver.mkt", root / "src/main.mkt")
        pkg = json.dumps(os.path.relpath(HERE.parent, root))
        (root / "Kamotsu.toml").write_text(
            '[package]\nname="profiles"\nversion="0.1.0"\nedition="2027"\n'
            '[toolchain]\nmakoto="0.1.0"\n[capabilities]\nio=true\n'
            f'[dependencies]\niroha_sccp={{path={pkg}}}\n'
        )
        subprocess.run([args.kamotsu.resolve(), "--package", root, "build"], check=True)
        expected = b"".join((root / f).read_bytes() for f in (
            "ethereum.hash", "bsc.hash", "ton.hash", "ton_testnet.hash", "genesis.hash",
            "ethereum.changed", "bsc.changed", "ton.changed", "active.changed",
        ))
        actual = bytes(map(int, subprocess.check_output([root / "target/debug/profiles"]).splitlines()))
        assert len(expected) == 9 * 32 and expected == actual
        print("9 stock Rust and native Makoto light-client profile hashes matched.")


if __name__ == "__main__":
    main()
