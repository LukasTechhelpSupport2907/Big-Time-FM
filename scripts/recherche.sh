#!/bin/sh
# Holt Logo und Texte vom Sender, damit sie in die App eingebaut werden können.
set -u
mkdir -p recherche assets/brand
UA="BigTimeFM-App-Build"
get() { curl -sSL --max-time 30 -A "$UA" -o "$2" -w "$1 -> %{http_code} %{content_type} %{size_download}\n" "$1" | tee -a recherche/quellen.txt; }
: > recherche/quellen.txt
for a in mainlogo logo; do get "https://backend.bigtimefm.de/api/?output=$a" "assets/brand/api-$a"; done
get https://bigtimefm.de/ recherche/start.html
grep -oE 'href="[^"#]+"' recherche/start.html | sed 's/href="//;s/"$//' | sort -u > recherche/links.txt
for p in karriere team bewerben bewerbung jobs mitmachen about ueber-uns sendeplan app kontakt partner; do get "https://bigtimefm.de/$p" "recherche/seite-$p.html"; done
grep -oE '(src|href|content)="[^"]+\.(png|svg|webp|jpg|jpeg|ico)[^"]*"' recherche/*.html | sed -E 's/.*="//;s/"$//' | sort -u > recherche/bilder.txt
i=0
grep -iE 'logo|icon|brand' recherche/bilder.txt | head -12 | while read -r u; do
  i=$((i+1)); case "$u" in http*) ;; /*) u="https://bigtimefm.de$u";; *) u="https://bigtimefm.de/$u";; esac
  get "$u" "assets/brand/web-$i-$(basename "${u%%\?*}" | tr -cd 'A-Za-z0-9._-')"
done
