#!/usr/bin/env python3
"""Generiert den README-Bildbereich ausschließlich aus docs/screenshots/."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
IMAGE_DIR = ROOT / "docs" / "screenshots"
README = ROOT / "README.md"
START = "<!-- DOCS-SCREENSHOTS:START -->"
END = "<!-- DOCS-SCREENSHOTS:END -->"
EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"}

def main():
    if not README.exists():
        raise SystemExit("README.md fehlt.")
    IMAGE_DIR.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in IMAGE_DIR.rglob("*")
                   if p.is_file() and p.suffix.lower() in EXTENSIONS)
    body = []
    for path in files:
        rel = path.relative_to(ROOT).as_posix()
        alt = re.sub(r"[-_]+", " ", path.stem).strip()
        body.extend([f"![{alt}]({rel})", ""])
    if not body:
        body = ["_Noch keine Screenshots in `docs/screenshots/` vorhanden._"]
    content = README.read_text(encoding="utf-8")
    if START not in content or END not in content:
        raise SystemExit(
            "README.md braucht die Marker "
            f"{START} und {END}. Siehe README_SCREENSHOTS_SETUP.md."
        )
    new_block = START + "\n" + "\n".join(body).rstrip() + "\n" + END
    updated = re.sub(re.escape(START) + r".*?" + re.escape(END),
                     lambda _: new_block, content, count=1, flags=re.S)
    if updated != content:
        README.write_text(updated, encoding="utf-8")
    print(f"{len(files)} Screenshot(s) in README eingetragen.")

if __name__ == "__main__":
    main()
