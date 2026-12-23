#!/usr/bin/env bash
# Builds the trindle-welcome Debian package into OUT (first argument, default deb-out).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$here")"
out="${1:-deb-out}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)"
arch="$(dpkg --print-architecture)"
stage="$out/trindle-welcome_${version}_${arch}"
main_without_welcome="1:0.9.0~beta11320"

export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/src --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$root=/src/trindle-welcome"

cargo build --release --offline --locked --manifest-path "$root/Cargo.toml" --target-dir "$root/target"

needs="$(ldd "$root/target/release/trindle-welcome" | awk '/=>/ {print $1}' | sort | tr '\n' ' ')"
for lib in $needs; do
    case "$lib" in
        libc.so.6|libgcc_s.so.1|libm.so.6|libxkbcommon.so.0|libwayland-client.so.0|libffi.so.8) ;;
        *) echo "trindle-welcome now needs $lib: add its package to the Depends line below and to this list ($needs)" >&2; exit 1 ;;
    esac
done

rm -rf "$stage" "$stage.deb"
install -d "$stage/DEBIAN" "$stage/usr/bin" "$stage/usr/share/applications" "$stage/usr/share/doc/trindle-welcome"
install -m 0755 "$root/target/release/trindle-welcome" "$stage/usr/bin/trindle-welcome"
install -m 0644 "$root/share/applications/trindle-welcome.desktop" "$stage/usr/share/applications/trindle-welcome.desktop"
cat > "$stage/usr/share/doc/trindle-welcome/copyright" <<'COPYRIGHT'
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: trindle-welcome
Source: https://github.com/trindle-os/trindle-welcome

Files: *
Copyright: 2026 the Trindle project
License: GPL-3.0-or-later
 On Debian systems the full text of the GNU General Public License version 3
 is in /usr/share/common-licenses/GPL-3.
Comment: The licences of the libraries built in are in
 /usr/share/licenses/trindle-welcome/third-party-notices.txt.
COPYRIGHT
chmod 0644 "$stage/usr/share/doc/trindle-welcome/copyright"
# A Debian changelog naming this version; the project's own history beside it.
printf '%s (%s) unstable; urgency=medium\n\n  * Version %s. Every change is in changelog.md.gz.\n\n -- Trindle <help@trindle.org>  %s\n' \
    trindle-welcome "$version" "$version" "$(LC_ALL=C date -R -u -d "@$(stat -c %Y "$root/CHANGELOG.md")")" | gzip -9n > "$stage/usr/share/doc/trindle-welcome/changelog.gz"
gzip -9n < "$root/CHANGELOG.md" > "$stage/usr/share/doc/trindle-welcome/changelog.md.gz"
chmod 0644 "$stage/usr/share/doc/trindle-welcome/changelog.gz" "$stage/usr/share/doc/trindle-welcome/changelog.md.gz"
# Outside /usr/share/doc, which a slimmed system leaves out: the licences must reach the person with the program.
install -d "$stage/usr/share/licenses/trindle-welcome"
python3 -I "$here/notices.py" "$root" > "$stage/usr/share/licenses/trindle-welcome/third-party-notices.txt"
chmod 0644 "$stage/usr/share/licenses/trindle-welcome/third-party-notices.txt"
install -d "$stage/usr/share/trindle-welcome/app-icons"
install -m 0644 "$root"/share/app-icons/*.png "$stage/usr/share/trindle-welcome/app-icons/"
for lang in "$root"/share/lang/*; do
    install -d "$stage/usr/share/trindle/lang/$(basename "$lang")"
    install -m 0644 "$lang"/*.ftl "$stage/usr/share/trindle/lang/$(basename "$lang")/"
done

glibc=$(objdump -T "$root/target/release/trindle-welcome" | grep -o 'GLIBC_[0-9.]*' | cut -c7- | sort -uV | tail -n 1)
[ -n "$glibc" ] || { echo "no glibc version found in trindle-welcome" >&2; exit 1; }
cat > "$stage/DEBIAN/control" <<CONTROL
Package: trindle-welcome
Version: $version
Section: misc
Priority: optional
Architecture: $arch
Depends: libc6 (>= $glibc), libffi8, libxkbcommon0, libwayland-client0, trindle-toolkit-lang
Replaces: trindle (<< $main_without_welcome)
Breaks: trindle (<< $main_without_welcome)
Maintainer: Trindle <help@trindle.org>
Description: The Welcome for Trindle: a short tour at the first login
 Opens once at the first login on a computer with Trindle, and again from All apps.
 Works only on a Wayland desktop.
CONTROL
cat > "$stage/DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if [ "$1" = configure ] && command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
POSTINST
chmod 0755 "$stage/DEBIAN/postinst"
dpkg-deb --root-owner-group --build "$stage" "$stage.deb" >/dev/null
echo "$stage.deb"
