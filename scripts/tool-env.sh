#!/usr/bin/env bash
# VibeMC toolchain environment. Source this to get node/npm/pnpm/cargo/java.
export VIBEMC_HOME=/home/blancocl/VibeMC
export PATH="/home/blancocl/.local/node-22/bin:/home/blancocl/.local/bin:/home/blancocl/bin:/home/blancocl/.cargo/bin:/usr/lib/jvm/temurin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
command -v node   >/dev/null || { echo "FATAL: node not found"; exit 127; }
command -v npm    >/dev/null || { echo "FATAL: npm not found"; exit 127; }
command -v cargo  >/dev/null || { echo "FATAL: cargo not found"; exit 127; }
command -v java   >/dev/null || { echo "FATAL: java not found"; exit 127; }
# pnpm is not installed yet; enable via corepack on first use.
echo "[tool-env] node=$(node --version 2>&1) npm=$(npm --version 2>&1) cargo=$(cargo --version 2>&1 | cut -d' ' -f1-2) java=$(java -version 2>&1 | head -1)"