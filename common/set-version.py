"""Change the version everywhere at once. Usage: make version NEW=0.2.3"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLACES = (
    ("rust/Cargo.toml", r'(?m)^(version = ")[^"]+(")'),
    ("rust/Cargo.lock", r'(name = "telegram-bot"\nversion = ")[^"]+(")'),
    ("rust/packaging/macos/Info.plist", r"(VersionString</key><string>)[^<]+(<)"),
    ("rust/packaging/macos/Info.plist", r"(BundleVersion</key><string>)[^<]+(<)"),
)


def main() -> None:
    new = sys.argv[1] if len(sys.argv) == 2 else ""
    if not re.fullmatch(r"\d+\.\d+\.\d+", new):
        raise SystemExit("Give the version as three numbers: make version NEW=0.2.3")
    for name, pattern in PLACES:
        path = ROOT / name
        text, count = re.subn(
            pattern, rf"\g<1>{new}\g<2>", path.read_text(encoding="utf-8"), count=1
        )
        if count != 1:
            raise SystemExit(f"The version was not found in {name}")
        path.write_text(text, encoding="utf-8", newline="\n")
        print(f"{name}: {new}")
    # The preview page shows the version in the reply to /test.
    node = shutil.which("node")
    if not node:
        raise SystemExit("Install Node.js and run: make site-texts")
    subprocess.run([node, str(ROOT / "common/export-locales.mjs")], check=True)


if __name__ == "__main__":
    main()
