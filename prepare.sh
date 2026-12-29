#!/bin/sh
set -eu
cd "$(dirname "$0")"
rev=89080eef6b0cd905d9cee2051d0f9ca1ff5e73e9
# Keep the board policy in src/. The patch only exposes the missing RMK API.
fingerprint="$rev $(sha256sum agar.patch | cut -d' ' -f1)"
if [ -d .rmk ]; then
    test "$(cat .rmk/.agar-source)" = "$fingerprint" || {
        echo 'RMK revision/patch changed. Move .rmk aside before rebuilding.' >&2
        exit 1
    }
    (cd .rmk && git apply --reverse --check -) < agar.patch
    exit 0
fi
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
if [ -n "${RMK_SOURCE:-}" ]; then
    repo=$RMK_SOURCE
else
    repo=$temp
    git init -q "$repo"
    git -C "$repo" fetch --depth 1 https://github.com/rmk-rs/rmk "$rev"
fi
git -C "$repo" archive "$rev" rmk rmk-config rmk-macro rmk-types README.md LICENSE-MIT LICENSE-APACHE > "$temp/src.tar"
mkdir "$temp/src"
tar -xf "$temp/src.tar" -C "$temp/src"
(cd "$temp/src" && git apply -) < agar.patch
printf '%s\n' "$fingerprint" > "$temp/src/.agar-source"
mv "$temp/src" .rmk
