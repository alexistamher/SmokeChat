#!/usr/bin/env bash
# Compila el server, lo deja en segundo plano en 127.0.0.1:8080 y espera a que responda.
set -euo pipefail
cd "$(dirname "$0")/../server"
cargo build --locked
nohup ./target/debug/smokechat-server > server.log 2>&1 &
curl --silent --show-error --fail --retry 20 --retry-delay 1 --retry-connrefused \
  http://127.0.0.1:8080/healthz
