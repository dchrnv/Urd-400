#!/bin/sh
# Собрать, если что-то изменилось, и запустить
here="$(cd "$(dirname "$0")" && pwd)"
if command -v cargo >/dev/null 2>&1 || [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$PATH:$HOME/.cargo/bin" cargo build --release --quiet --manifest-path "$here/Cargo.toml" && exec "$here/target/release/urd" "$@"
fi
[ -x "$here/bin/urd" ] && exec "$here/bin/urd" "$@"
echo "Не нашёл ни Rust, ни готовую программу. Rust ставится так: https://rustup.rs"; exit 1
