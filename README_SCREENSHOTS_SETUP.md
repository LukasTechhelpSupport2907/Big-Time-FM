# BIGTIMEFM – CI/CD einrichten

Die ZIP basiert auf dem hochgeladenen BIGTIMEFM-Quellcode. Darin ist ein Rust-Projekt
mit `Cargo.toml`, Version **1.3.0**, `src/`, `assets/` und `packaging/` enthalten.

## Dateien ins Repository kopieren

Kopiere diese Dateien in die entsprechenden Stellen deines GitHub-Repositories:

- `.github/workflows/bigtimefm-ci-cd.yml`
- `scripts/update_readme_screenshots.py`

Die vorhandenen Quellcode-, `Cargo.toml`-, `Cargo.lock`- und Packaging-Dateien
bleiben im Repository. Der Workflow erwartet insbesondere:
- `Cargo.toml` und `Cargo.lock`
- `src/`
- `packaging/bigtimefm.desktop`
- `packaging/bigtimefm.png`

## README-Galerie aktivieren

Füge in deine bestehende `README.md` an der gewünschten Stelle diese Zeilen ein:

```markdown
## Screenshots

<!-- DOCS-SCREENSHOTS:START -->
<!-- DOCS-SCREENSHOTS:END -->
```

Lege deine Bilder unter `docs/screenshots/` ab. Unterstützt werden PNG, JPG,
JPEG, GIF, WEBP und SVG; Unterordner werden ebenfalls durchsucht.

## Was automatisch passiert

- Bei Pull Requests und Pushes auf `main`: rustfmt, `cargo check`, Clippy und `cargo test`.
- Bei einem Tag wie `v1.3.0`: Release-Build, Erstellung eines Debian-Pakets für AMD64,
  Paketprüfung und Veröffentlichung des `.deb`-Pakets im GitHub Release.
- Bei Pushes auf `main`: README-Screenshot-Galerie aus `docs/screenshots/` aktualisieren.

## Neues Release erstellen

Die Versionsnummer in `Cargo.toml` muss zum Tag passen. Aktuell ist im bereitgestellten
Quellcode `1.3.0` eingetragen. Nach dem Commit und Push:

```bash
git tag v1.3.0
git push origin v1.3.0
```

GitHub Actions baut dann `bigtimefm_1.3.0_amd64.deb` und hängt es an das Release
`v1.3.0` an.

Für Version 1.4.0 zuerst `Cargo.toml` aktualisieren und committen, danach Tag `v1.4.0`
pushen.

## GitHub-Berechtigungen

Unter **Settings → Actions → General → Workflow permissions** muss
**Read and write permissions** aktiviert sein, damit der Workflow Release-Dateien
veröffentlichen und die README aktualisieren darf.

## Wichtige Hinweise

- Der Workflow baut derzeit ein Debian-Paket für **Linux AMD64**. ARM-Builds und AppImage
  sind in dieser ersten Pipeline nicht enthalten.
- Der Workflow erstellt keine neue Release-Version bei jedem normalen Push; eine
  Veröffentlichung erfolgt erst durch einen passenden `v*`-Tag.
- Im Quellcode-ZIP sind keine separaten automatisierten Tests sichtbar. `cargo test`
  wird trotzdem ausgeführt; falls keine Tests definiert sind, prüft Cargo das Projekt
  ohne zusätzliche Testfälle.
- Die `Depends`-Liste des Debian-Pakets ist eine anfängliche Linux-Laufzeitliste und
  sollte auf den Zielsystemen getestet werden.
