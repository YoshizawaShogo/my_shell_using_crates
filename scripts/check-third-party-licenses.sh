#!/bin/bash
# 依存クレートのライセンス表記 (THIRD-PARTY-LICENSES.txt) が、今の依存に追従しているか確認する。
# 依存を更新したら再生成してコミットする:
#   cargo about generate --offline --locked --fail -o THIRD-PARTY-LICENSES.txt about.hbs
# 必要なツール: cargo install cargo-about --locked --features cli
set -euo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
cargo about generate --offline --locked --fail -o "$tmp" about.hbs
if ! cmp -s "$tmp" THIRD-PARTY-LICENSES.txt; then
    echo "THIRD-PARTY-LICENSES.txt is out of date. Regenerate it with:" >&2
    echo "  cargo about generate --offline --locked --fail -o THIRD-PARTY-LICENSES.txt about.hbs" >&2
    exit 1
fi
