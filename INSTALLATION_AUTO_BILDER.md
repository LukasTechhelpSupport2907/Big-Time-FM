# Automatische README-Bildergalerie

Diese Dateien ins Repository übernehmen:

- `README.md` ins Repository-Hauptverzeichnis
- `scripts/update_readme_images.py`
- `.github/workflows/update-readme-images.yml`

Unter **GitHub → Settings → Actions → General → Workflow permissions** muss
Schreibzugriff auf Inhalte erlaubt sein (**Read and write permissions**).

Danach erkennt der Workflow unterstützte Bilddateien in `docs/` (auch in
Unterordnern) und aktualisiert den Bildbereich in der README automatisch,
sobald Änderungen an `docs/` auf `main` gepusht werden.

Lokal testen:

```bash
python3 scripts/update_readme_images.py
```
