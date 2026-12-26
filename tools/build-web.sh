#!/usr/bin/env bash
# Construiește modulul WebAssembly și o pagină unică, offline, cu modulul înglobat.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p polyarcade-web
mkdir -p dist
cp target/wasm32-unknown-unknown/release/polyarcade_web.wasm dist/
python3 - <<'PY'
import base64, pathlib, re
wasm = pathlib.Path("dist/polyarcade_web.wasm").read_bytes()
html = pathlib.Path("web/index.html").read_text(encoding="utf-8")
modem = pathlib.Path("web/modem.js").read_text(encoding="utf-8").replace("if (typeof module !== \"undefined\") module.exports = Modem;", "")
assert html.count("/*__MODEM__*/") == 1
html = html.replace("/*__MODEM__*/", modem)
assert html.count("__WASM_B64__") == 1
version = re.search(r'^version = "([^"]+)"$', pathlib.Path("Cargo.toml").read_text(encoding="utf-8"), re.M).group(1)
assert html.count("__VERSION__") == 2
html = html.replace("__VERSION__", version)
pathlib.Path("dist/index.html").write_text(html.replace("__WASM_B64__", base64.b64encode(wasm).decode()), encoding="utf-8")
print(f"dist/index.html: {len(wasm)} octeți WASM înglobați")
PY
