#!/bin/sh
#
# ccxiu installer.
#
# Downloads a prebuilt ccxiu from GitHub Releases, verifies it, and places it on
# your PATH. No Rust toolchain and no clone required.
#
#   curl -fsSL https://raw.githubusercontent.com/codedaptive/xiu/main/install.sh | sh
#
# Upgrade:   re-run the curl command.
# Uninstall: curl -fsSL https://raw.githubusercontent.com/codedaptive/xiu/main/install.sh | sh -s -- --uninstall
#
# Environment:
#   CCXIU_VERSION      release tag to install (default: latest stable; a gamma
#                      pre-release such as v0.1.0-gamma1 must be named here)
#   CCXIU_INSTALL_DIR  binary location   (default: ~/.ccxiu/bin)
#   CCXIU_BIN_DIR      PATH link dir     (default: ~/.local/bin)
#   CCXIU_REPO         GitHub owner/repo (default: codedaptive/xiu)
set -eu

REPO="${CCXIU_REPO:-codedaptive/xiu}"

# The release's minisign public key: its key ID and its base64 line. Embedded
# because under `curl | sh` there is no repository to read it from. It is the
# Codedaptive release key every Code Chi tool uses; distribution/minisign.pub
# holds the same key.
MINISIGN_KEY_ID="BC4D1E6ABCB5B788"
MINISIGN_PUBKEY="RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12"

# macOS: the binary must be signed by an Apple-issued certificate of Codedaptive's
# team (G94X5T5GK7, the Developer ID Application identity release.yml signs with).
# Gatekeeper alone accepts any notarized publisher; this pins ours.
MACOS_CODESIGN_REQUIREMENT="${CCXIU_MACOS_CODESIGN_REQUIREMENT:-anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\"}"
INSTALL_DIR="${CCXIU_INSTALL_DIR:-$HOME/.ccxiu/bin}"
BIN_DIR="${CCXIU_BIN_DIR:-$HOME/.local/bin}"

if [ "${1:-}" = "--uninstall" ]; then
  # Remove only what install placed: the binary, the folder if that leaves it
  # empty, and the PATH link if it points into the install folder.
  if [ -L "$BIN_DIR/ccxiu" ] && [ "$(readlink "$BIN_DIR/ccxiu")" = "$INSTALL_DIR/ccxiu" ]; then
    rm -f "$BIN_DIR/ccxiu"
  fi
  rm -f "$INSTALL_DIR/ccxiu"
  rmdir "$INSTALL_DIR" 2>/dev/null || true
  if [ "$INSTALL_DIR" = "$HOME/.ccxiu/bin" ]; then
    rmdir "$HOME/.ccxiu" 2>/dev/null || true
  fi
  echo "ccxiu removed ($INSTALL_DIR/ccxiu and its link in $BIN_DIR); other files were left."
  exit 0
fi

# No release key, no install: a download is never placed unverified.
case "$MINISIGN_KEY_ID$MINISIGN_PUBKEY" in
  *PLACEHOLDER*)
    echo "ccxiu: this installer carries no release signing key yet, so it cannot verify a download; nothing was installed." >&2
    exit 1
    ;;
esac

# 1. Detect the platform: the asset is ccxiu-<version>-<os>-<arch>.tar.gz.
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "ccxiu: unsupported OS '$os'. On Windows use install.ps1." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "ccxiu: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
if [ "$os" = macos ] && [ "$arch" = x86_64 ]; then
  if [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
    arch="arm64"
  else
    echo "ccxiu: Intel Macs are not supported; macOS builds are Apple Silicon (arm64) only. Nothing was installed." >&2
    exit 1
  fi
fi
target="${os}-${arch}"

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "ccxiu: sha256sum or shasum is required to verify the download." >&2
    exit 1
  fi
}

verify_checksum() {
  file="$1"; checksums_file="$2"; asset_name="$3"
  expected="$(awk -v name="$asset_name" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$checksums_file")" \
    || { echo "ccxiu: no checksum for $asset_name in checksums.txt." >&2; exit 1; }
  actual="$(sha256_file "$file")"
  if [ "$actual" != "$expected" ]; then
    echo "ccxiu: checksum mismatch for $asset_name." >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
}

verify_minisign() {
  checksums_file="$1"; sig_file="$2"; pub_key_file="$3"
  if ! command -v minisign >/dev/null 2>&1; then
    echo "ccxiu: minisign is required to verify the release signature and was not found." >&2
    echo "  Debian/Ubuntu:  apt-get install minisign" >&2
    echo "  Arch:           pacman -S minisign" >&2
    echo "  Fedora:         dnf install minisign" >&2
    echo "  Homebrew (any): brew install minisign" >&2
    exit 1
  fi
  minisign -V -p "$pub_key_file" -m "$checksums_file" -x "$sig_file" \
    || { echo "ccxiu: signature verification FAILED for checksums.txt; do not proceed." >&2; exit 1; }
}

# 2. Resolve the version: the releases/latest web redirect (no API limit), then the API.
version="${CCXIU_VERSION:-}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || { echo "ccxiu: could not resolve the latest version; set CCXIU_VERSION (for example v0.1.0-gamma1)." >&2; exit 1; }
case "$version" in
  v*) ;;
  *) version="v$version" ;;
esac

# 3. Download the archive, checksums.txt and its signature; verify before extracting.
asset="ccxiu-${version}-${target}.tar.gz"
base="https://github.com/$REPO/releases/download/$version"
echo "Installing ccxiu $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$base/$asset" -o "$tmp/ccxiu.tar.gz" || { echo "ccxiu: download failed: $base/$asset" >&2; exit 1; }
curl -fsSL "$base/checksums.txt" -o "$tmp/checksums.txt" || { echo "ccxiu: download failed: $base/checksums.txt" >&2; exit 1; }
curl -fsSL "$base/checksums.txt.minisig" -o "$tmp/checksums.txt.minisig" \
  || { echo "ccxiu: download failed: $base/checksums.txt.minisig" >&2; exit 1; }

verify_checksum "$tmp/ccxiu.tar.gz" "$tmp/checksums.txt" "$asset"

# The embedded public key (MINISIGN_KEY_ID and MINISIGN_PUBKEY, at the top).
_pub_key="$tmp/minisign.pub"
printf 'untrusted comment: minisign public key %s\n%s\n' "$MINISIGN_KEY_ID" "$MINISIGN_PUBKEY" \
  > "$_pub_key"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$_pub_key"

# Refuse any archive member that is absolute or climbs out with '..'.
members_list="$tmp/members.txt"
tar -tzf "$tmp/ccxiu.tar.gz" > "$members_list"
while IFS= read -r member; do
  case "$member" in
    /*|..|../*|*/..|*/../*) echo "ccxiu: archive rejected: unsafe member path '$member'." >&2; exit 1 ;;
  esac
done < "$members_list"
tar -xzf "$tmp/ccxiu.tar.gz" -C "$tmp"
[ -f "$tmp/ccxiu" ] || { echo "ccxiu: the archive did not contain the ccxiu binary." >&2; exit 1; }

# macOS: the signature, the pinned publisher and Gatekeeper, before placing it.
if [ "$os" = "macos" ]; then
  codesign --verify --deep --strict --requirement "=$MACOS_CODESIGN_REQUIREMENT" "$tmp/ccxiu" \
    || { echo "ccxiu: codesign verification failed (signature or signer identity)." >&2; exit 1; }
  spctl --assess --type open --context context:primary-signature "$tmp/ccxiu" \
    || { echo "ccxiu: Gatekeeper assessment failed." >&2; exit 1; }
fi

# 4. Place the binary; link it onto PATH.
mkdir -p "$INSTALL_DIR" "$BIN_DIR"
install -m 0755 "$tmp/ccxiu" "$INSTALL_DIR/ccxiu"
ln -sf "$INSTALL_DIR/ccxiu" "$BIN_DIR/ccxiu"
echo "Installed  $INSTALL_DIR/ccxiu"
echo "Linked     $BIN_DIR/ccxiu"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo ""
    echo "$BIN_DIR is not on your PATH. Add it:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac

# A different ccxiu earlier on PATH wins over the one just installed.
_winner=""
_saved_ifs="$IFS"
IFS=:
for _dir in $PATH; do
  [ -n "$_dir" ] || continue
  if [ -f "$_dir/ccxiu" ] && [ -x "$_dir/ccxiu" ]; then _winner="$_dir/ccxiu"; break; fi
done
IFS="$_saved_ifs"
if [ -n "$_winner" ] && [ "$_winner" != "$BIN_DIR/ccxiu" ]; then
  echo ""
  echo "WARNING: another ccxiu on your PATH shadows this install: $_winner"
  echo "Remove it, or put $BIN_DIR first on your PATH."
fi

echo ""
"$INSTALL_DIR/ccxiu" --version
echo "Next: run \`ccxiu --help\` in a repository Code Chi Ting has indexed."
