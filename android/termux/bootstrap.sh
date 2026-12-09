#!/data/data/com.termux/files/usr/bin/bash
# Stages the part of ~/.vsrustium/app the APK reads into shared media; the APK cannot read Termux home. Run once after
# extracting vsrustium-termux-arm64.tar.gz into ~/.vsrustium (android/termux/README.md).
set -euo pipefail
dest="$HOME/.vsrustium"
shared="/sdcard/Android/media/dev.vsrustium.android/app"

test -d "$dest/app/extensions" || { echo "Extract the runtime into ~/.vsrustium first (android/termux/README.md)." >&2; exit 1; }
command -v bun >/dev/null 2>&1 || { echo "Install Bun in Termux: pkg install bun" >&2; exit 1; }
mkdir -p "$shared/extensions"
cp "$dest/app/product.json" "$shared/product.json"
for ext in "$dest/app/extensions"/*/; do
	name="$(basename "$ext")"
	rm -rf "$shared/extensions/$name"
	mkdir -p "$shared/extensions/$name"
	# Shared media mounts no symlinks; the APK reads package.json and media, not node_modules.
	tar -C "$ext" --exclude node_modules -cf - . | tar -C "$shared/extensions/$name" -xf -
done
echo "VSRustium runtime staged. Open VSRustium."
