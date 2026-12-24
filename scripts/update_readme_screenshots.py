#!/usr/bin/env python3
"""Aktualisiert die Screenshot-Galerie in README.md anhand von docs/screenshots/."""

from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
SCREENSHOTS_DIR = ROOT / "docs" / "screenshots"
README = ROOT / "README.md"

START = "<!-- DOCS-SCREENSHOTS:START -->"
END = "<!-- DOCS-SCREENSHOTS:END -->"
IMAGE_EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"}

def main():
    if not README.exists():
        raise SystemExit("README.md wurde nicht gefunden.")

    README.parent.mkdir(parents=True, exist_ok=True)
    SCREENSHOTS_DIR.mkdir(parents=True, exist_ok=True)

    images = sorted(
        p for p in SCREENSHOTS_DIR.rglob("*")
        if p.is_file() and p.suffix.lower() in IMAGE_EXTENSIONS
    )

    gallery = []
    if images:
        for image in images:
            relative = image.relative_to(ROOT).as_posix()
            alt = re.sub(r"[-_]+", " ", image.stem).strip()
            gallery.append(f'![{alt}]({relative})')
            gallery.append("")
    else:
        gallery.append("_Noch keine Screenshots vorhanden. Lege Bilder in `docs/screenshots/` ab._")

    content = README.read_text(encoding="utf-8")
    if START not in content or END not in content:
        raise SystemExit("Die Screenshot-Markierungen fehlen in README.md.")

    replacement = START + "\n" + "\n".join(gallery).rstrip() + "\n" + END
    updated = re.sub(
        re.escape(START) + r".*?" + re.escape(END),
        lambda _: replacement,
        content,
        count=1,
        flags=re.DOTALL,
    )

    if updated != content:
        README.write_text(updated, encoding="utf-8")
        print(f"README aktualisiert: {len(images)} Screenshot(s) gefunden.")
    else:
        print(f"README ist aktuell: {len(images)} Screenshot(s) gefunden.")

if __name__ == "__main__":
    main()
