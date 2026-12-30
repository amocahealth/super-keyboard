#!/usr/bin/env bash
# Installs the Super Keyboard Vietnamese and Japanese engines for IBus from
# source, so the physical keyboard can type in every application.
#
#   apps/super-keyboard-ibus/install.sh              build, install, add the input source
#   apps/super-keyboard-ibus/install.sh --uninstall  remove it again
#
# Installing the .deb does the same (except adding the input sources). Needs
# sudo for the engine, component file, and Japanese dictionary notices.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
bin=/usr/libexec/super-keyboard-ibus
component=/usr/share/ibus/component/super-keyboard.xml
notices=/usr/share/doc/super-keyboard/THIRD_PARTY_NOTICES.md

sources() { gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || echo "@a(ss) []"; }

if [ "${1:-}" = "--uninstall" ]; then
    current="$(sources)"
    if [[ "$current" == *"super-keyboard"* ]]; then
        updated="$(python3 -c 'import ast,sys; s=ast.literal_eval(sys.argv[1].removeprefix("@a(ss) ")); removed={("ibus","super-keyboard"),("ibus","super-keyboard-japanese")}; print([x for x in s if x not in removed])' "$current")"
        gsettings set org.gnome.desktop.input-sources sources "$updated"
    fi
    sudo rm -f "$bin" "$component" "$notices"
    ibus write-cache --system >/dev/null 2>&1 || true
    ibus restart >/dev/null 2>&1 || true
    echo "Removed the Super Keyboard input method."
    exit 0
fi

command -v ibus >/dev/null || { echo "IBus is not installed: sudo apt install ibus" >&2; exit 1; }

echo "Building the engine..."
cargo build --release -p super-keyboard-ibus --manifest-path "$root/Cargo.toml"

echo "Installing IBus engines and their notices (sudo)..."
sudo install -Dm755 "$root/target/release/super-keyboard-ibus" "$bin"
sudo install -Dm644 "$here/data/super-keyboard.xml" "$component"
sudo install -Dm644 "$root/docs/THIRD_PARTY_NOTICES.md" "$notices"
sudo ibus write-cache --system >/dev/null 2>&1 || true

echo "Restarting IBus..."
ibus restart >/dev/null 2>&1 || true
for _ in $(seq 30); do ibus list-engine 2>/dev/null | grep -q super-keyboard && break; sleep 0.5; done

current="$(sources)"
if command -v gsettings >/dev/null; then
    updated="$(python3 -c 'import ast,sys; s=ast.literal_eval(sys.argv[1].removeprefix("@a(ss) ")); wanted=[("ibus","super-keyboard"),("ibus","super-keyboard-japanese")]; print(s+[x for x in wanted if x not in s])' "$current")"
    gsettings set org.gnome.desktop.input-sources sources "$updated"
    echo "Added Vietnamese and Japanese (Super Keyboard) to your input sources."
fi

cat <<'MSG'

Done. Switch input source with Super+Space, or from the indicator in the top
bar. Choose Vietnamese (Super Keyboard) or Japanese (Super Keyboard); each
source enables its language and shares settings with the corresponding app
toggle. Japanese candidates cycle with Space and are selected with number keys.
MSG
