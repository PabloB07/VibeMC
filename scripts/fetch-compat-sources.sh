#!/usr/bin/env bash
# Descarga snapshots de fuentes OFICIALES para el registro de compatibilidad.
# Ejecutar antes de `python3 scripts/build-registry.py`.
# Cada archivo queda como evidencia auditable de los datos usados.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/generator/compatibility/sources"
mkdir -p "$OUT"
UA="VibeMC-research"
echo "descargando snapshots oficiales en $OUT"
curl -sS -A "$UA" --max-time 60 "https://fill.papermc.io/v3/projects/paper/versions"  -o "$OUT/papermc-paper-versions.json"
curl -sS -A "$UA" --max-time 60 "https://fill.papermc.io/v3/projects/folia/versions" -o "$OUT/papermc-folia-versions.json"
curl -sS -A "$UA" --max-time 60 "https://repo.papermc.io/repository/maven-public/io/papermc/paper/paper-api/maven-metadata.xml" -o "$OUT/papermc-io-papermc-paper-paper-api.xml"
curl -sS -A "$UA" --max-time 60 "https://repo.papermc.io/repository/maven-public/dev/folia/folia-api/maven-metadata.xml" -o "$OUT/papermc-dev-folia-folia-api.xml"
curl -sS -A "$UA" --max-time 60 "https://hub.spigotmc.org/nexus/content/repositories/snapshots/org/spigotmc/spigot-api/maven-metadata.xml" -o "$OUT/spigotmc-spigot-api-snapshots.xml"
curl -sS -A "$UA" --max-time 60 "https://repo.purpurmc.org/snapshots/org/purpurmc/purpur/purpur-api/maven-metadata.xml" -o "$OUT/purpur-api.xml"
curl -sS -A "$UA" --max-time 60 "https://api.purpurmc.org/v2/purpur" -o "$OUT/purpur-api-v2.json"
curl -sS -A "$UA" --max-time 60 "https://repo.papermc.io/repository/maven-public/io/papermc/paperweight/paperweight-userdev/maven-metadata.xml" -o "$OUT/papermc-paperweight-userdev.xml"
curl -sS -A "$UA" --max-time 60 "https://maven.leafmc.one/snapshots/cn/dreeam/leaf/leaf-api/maven-metadata.xml" -o "$OUT/leafmc-leaf-api.xml"
for f in "$OUT"/*.xml "$OUT"/*.json; do echo "  $(basename "$f") $(wc -c < "$f") bytes"; done
echo "listo. Ahora: python3 scripts/build-registry.py"