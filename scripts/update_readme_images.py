#!/usr/bin/env python3
"""Regenerate the README image gallery from supported images under docs/."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = ROOT / "README.md"
DOCS = ROOT / "docs"
START = "<!-- DOCS-IMAGES:START -->"
END = "<!-- DOCS-IMAGES:END -->"
EXTENSIONS = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"}

def main():
    text = README.read_text(encoding="utf-8")
    if START not in text or END not in text:
        raise SystemExit("README image markers are missing.")

    images = sorted(
        (p for p in DOCS.rglob("*") if p.is_file() and p.suffix.lower() in EXTENSIONS),
        key=lambda p: p.as_posix().lower(),
    ) if DOCS.exists() else []

    lines = []
    for path in images:
        relative = path.relative_to(ROOT).as_posix()
        alt = path.stem.replace("-", " ").replace("_", " ")
        lines.append(f"![{alt}]({relative})")

    gallery = "\n\n".join(lines) if lines else "_Noch keine Bilder im Ordner `docs/` gefunden._"
    before, remainder = text.split(START, 1)
    _, after = remainder.split(END, 1)
    updated = before + START + "\n\n" + gallery + "\n\n" + END + after

    if updated != text:
        README.write_text(updated, encoding="utf-8")
    print(f"README-Bildergalerie aktualisiert: {len(images)} Bild(er).")

if __name__ == "__main__":
    main()
