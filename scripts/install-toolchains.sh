#!/usr/bin/env bash
# Instala y valida Gradle gestionado por VibeMC en ~/.cache/vibemc.
set -euo pipefail
CACHE="${HOME}/.cache/vibemc"
GRADLE_VERSION="9.9.3"   # verificado contra docs.gradle.org (JDK 25 requiere >= 9.1.0)
GRADLE_DIR="${CACHE}/gradle-${GRADLE_VERSION}"
GRADLE_URL="https://services.gradle.org/distributions/gradle-${GRADLE_VERSION}-bin.zip"
CHECKSUM_URL="${GRADLE_URL}.sha256"
MIN_ZIP_BYTES=50000000

if [ -x "${GRADLE_DIR}/bin/gradle" ] &&
   find "${GRADLE_DIR}/lib" -name '*.jar' -exec unzip -tq {} \; >/dev/null 2>&1 &&
   jar tf "${GRADLE_DIR}/lib/kotlin-compiler-embeddable-2.4.21-min.jar" 2>/dev/null |
     grep -q '^org/jetbrains/kotlin/cli/common/environment/UtilKt.class$' &&
   "${GRADLE_DIR}/bin/gradle" --version >/dev/null 2>&1; then
  echo "${GRADLE_DIR}/bin/gradle"
  exit 0
fi

mkdir -p "${CACHE}"
TMP="$(mktemp -d "${CACHE}/gradle-install.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
ZIP="${TMP}/gradle.zip"
echo "descargando Gradle ${GRADLE_VERSION} desde services.gradle.org"
curl -fSL --retry 3 --retry-delay 2 --max-time 900 -o "${ZIP}" "${GRADLE_URL}"
SIZE=$(wc -c < "${ZIP}")
if [ "${SIZE}" -lt "${MIN_ZIP_BYTES}" ]; then
  echo "FATAL: descarga incompleta (${SIZE} bytes)" >&2
  exit 1
fi

curl -fSL --retry 3 --retry-delay 2 --max-time 120 -o "${TMP}/gradle.sha256" "${CHECKSUM_URL}"
EXPECTED="$(tr -d '[:space:]' < "${TMP}/gradle.sha256")"
ACTUAL="$(sha256sum "${ZIP}" | cut -d ' ' -f 1)"
if [ "${EXPECTED}" != "${ACTUAL}" ]; then
  echo "FATAL: checksum SHA-256 de Gradle no coincide" >&2
  exit 1
fi

unzip -tq "${ZIP}"
unzip -q "${ZIP}" -d "${TMP}"
CANDIDATE="${TMP}/gradle-${GRADLE_VERSION}"
if ! find "${CANDIDATE}/lib" -name '*.jar' -exec unzip -tq {} \; >/dev/null 2>&1; then
  echo "FATAL: la distribución contiene JAR truncados o dañados" >&2
  exit 1
fi
if ! jar tf "${CANDIDATE}/lib/kotlin-compiler-embeddable-2.4.21-min.jar" |
     grep -q '^org/jetbrains/kotlin/cli/common/environment/UtilKt.class$'; then
  echo "FATAL: falta UtilKt en el compilador Kotlin incluido en Gradle" >&2
  exit 1
fi
"${CANDIDATE}/bin/gradle" --version >/dev/null

if [ -e "${GRADLE_DIR}" ]; then
  mv "${GRADLE_DIR}" "${TMP}/gradle-old"
fi
if ! mv "${CANDIDATE}" "${GRADLE_DIR}"; then
  if [ -e "${TMP}/gradle-old" ]; then
    mv "${TMP}/gradle-old" "${GRADLE_DIR}"
  fi
  echo "FATAL: no se pudo instalar Gradle en ${GRADLE_DIR}" >&2
  exit 1
fi

echo "${GRADLE_DIR}/bin/gradle"