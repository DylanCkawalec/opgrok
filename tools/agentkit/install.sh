#!/usr/bin/env bash
# agentkit installer: open-source CLI tools, user-local where possible.
# apt (system), prebuilt GitHub release binaries -> ~/.local/bin, Python tools in a
# private venv (~/.local/share/agentkit/venv), npm tools under ~/.local (npm prefix).
# Each step is independent: a failure is reported and skipped. No credentials, no AI.
# Usage: tools/agentkit/install.sh   (then: tools/agentkit/versions.sh > tools/agentkit/VERSIONS.md)
# shellcheck disable=SC2015  # "A && ok || fail" is the intended report-and-continue idiom
set -uo pipefail
BIN="$HOME/.local/bin"; mkdir -p "$BIN"
VENV="$HOME/.local/share/agentkit/venv"
TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
ok()   { echo "OK   $*"; }
fail() { echo "FAIL $*"; }

# 1. apt (needs sudo; Debian 13 has these packaged)
if sudo -n true 2>/dev/null; then
  for p in xz-utils unzip ripgrep fd-find jq shellcheck pandoc graphviz sqlite3 hyperfine just pipx; do
    sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --fix-missing "$p" >/dev/null 2>&1 && ok "apt $p" || fail "apt $p"
  done
  [[ -x /usr/bin/fdfind ]] && ln -sf /usr/bin/fdfind "$BIN/fd"
else
  fail "apt (no passwordless sudo)"
fi

# 2. prebuilt release binaries (x86_64 Linux), pinned versions
gh() { echo "https://github.com/$1/releases/download/$2/$3"; }
fetch() { curl -fsSL --retry 3 -o "$TMP/$2" "$1"; }
inst() { # name url archive-name path-in-archive
  local name=$1 url=$2 arc=$3 inner=$4
  if fetch "$url" "$arc"; then
    case "$arc" in
      *.tar.gz|*.tgz) tar -xzf "$TMP/$arc" -C "$TMP" ;;
      *.tar.xz) tar -xJf "$TMP/$arc" -C "$TMP" ;;
      *.zip) (cd "$TMP" && unzip -oq "$arc") ;;
      *.gz) gunzip -f "$TMP/$arc" ;;
    esac
    install -m 0755 "$TMP/$inner" "$BIN/$name" && ok "bin $name" || fail "bin $name (install)"
  else
    fail "bin $name (download $url)"
  fi
}
inst yq        "$(gh mikefarah/yq v4.54.1 yq_linux_amd64)" yq_linux_amd64.bin yq_linux_amd64.bin
inst ast-grep  "$(gh ast-grep/ast-grep 0.45.3 app-x86_64-unknown-linux-gnu.zip)" ast-grep.zip ast-grep
inst typst     "$(gh typst/typst v0.15.1 typst-x86_64-unknown-linux-musl.tar.xz)" typst.tar.xz typst-x86_64-unknown-linux-musl/typst
inst d2        "$(gh d2lang/d2 v0.9.0 d2-v0.9.0-linux-amd64.tar.gz)" d2.tar.gz d2-v0.9.0/bin/d2
inst vale      "$(gh vale-cli/vale v3.24.0 vale_3.24.0_Linux_64-bit.tar.gz)" vale.tar.gz vale
inst lychee    "$(gh lycheeverse/lychee lychee-v0.24.2 lychee-x86_64-unknown-linux-gnu.tar.gz)" lychee.tar.gz lychee-x86_64-unknown-linux-gnu/lychee
inst duckdb    "$(gh duckdb/duckdb v1.5.6 duckdb_cli-linux-amd64.gz)" duckdb.gz duckdb
inst cargo-nextest "$(gh nextest-rs/nextest cargo-nextest-0.9.146 cargo-nextest-0.9.146-x86_64-unknown-linux-gnu.tar.gz)" nextest.tar.gz cargo-nextest
inst sccache   "$(gh mozilla/sccache v0.18.0 sccache-v0.18.0-x86_64-unknown-linux-musl.tar.gz)" sccache.tar.gz sccache-v0.18.0-x86_64-unknown-linux-musl/sccache

# 3. Python tools in a private venv (PEP 668 safe), symlinked into ~/.local/bin
if [[ -x "$VENV/bin/python" ]] || python3 -m venv "$VENV"; then
  for p in ruff datasette duckdb; do
    "$VENV/bin/pip" install -q "$p" && ok "pip $p" || fail "pip $p"
  done
  ln -sf "$VENV/bin/ruff" "$BIN/ruff"; ln -sf "$VENV/bin/datasette" "$BIN/datasette"
else
  fail "venv $VENV"
fi

# 4. npm tools under ~/.local (no sudo)
npm install -g --prefix "$HOME/.local" markdownlint-cli2 >/dev/null 2>&1 && ok "npm markdownlint-cli2" || fail "npm markdownlint-cli2"
# mermaid-cli only when a headless Chrome/Chromium works (puppeteer uses it; no bundled download)
CHROME="$(command -v google-chrome || command -v chromium || command -v chromium-browser || true)"
if [[ -n "$CHROME" ]] && "$CHROME" --headless=new --no-sandbox --disable-gpu --dump-dom about:blank >/dev/null 2>&1; then
  PUPPETEER_SKIP_DOWNLOAD=1 npm install -g --prefix "$HOME/.local" @mermaid-js/mermaid-cli >/dev/null 2>&1 \
    && ok "npm @mermaid-js/mermaid-cli (chrome: $CHROME)" || fail "npm @mermaid-js/mermaid-cli"
else
  fail "npm @mermaid-js/mermaid-cli skipped (no working headless chromium)"
fi
echo "done. Add ~/.local/bin to PATH (the justfile does this for its recipes)."
