# Automatische Screenshot-Galerie für BIGTIMEFM

Diese Dateien sorgen dafür, dass die README.md automatisch alle Bilder aus
`docs/screenshots/` anzeigt.

## Dateien übernehmen

Kopiere die folgenden Dateien in dein Repository und überschreibe die bisherige
README nur, wenn du den hier enthaltenen README-Aufbau übernehmen möchtest:

- `README.md`
- `scripts/update_readme_screenshots.py`
- `.github/workflows/update-readme-screenshots.yml`

Deine Screenshots gehören ausschließlich in:

```text
docs/
└── screenshots/
    ├── startseite.png
    ├── player.webp
    └── einstellungen.jpg
```

Unterstützte Formate: PNG, JPG, JPEG, GIF, WEBP und SVG. Unterordner innerhalb
von `docs/screenshots/` werden ebenfalls durchsucht.

## GitHub Actions aktivieren

1. Öffne dein Repository auf GitHub.
2. Gehe zu **Settings → Actions → General**.
3. Scrolle zu **Workflow permissions**.
4. Aktiviere **Read and write permissions** und speichere.

## Funktion testen

Nach dem Push der Dateien wird die Galerie bei Änderungen unter
`docs/screenshots/` automatisch aktualisiert. Du kannst den Workflow auch
unter **Actions → README-Screenshots aktualisieren → Run workflow** manuell starten.

Alternativ lokal im Projektverzeichnis:

```bash
python3 scripts/update_readme_screenshots.py
```

Wichtig: Die Bilddateien müssen im Git-Repository liegen und mitgepusht werden.
Die README referenziert sie über relative Pfade, damit GitHub sie direkt anzeigt.
