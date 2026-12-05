#!/bin/sh
# Graj z AI: installer for macOS and Linux.
#   curl -fsSL https://raw.githubusercontent.com/mi4uu/graj-z-ejaj-ala-niewszczepionke/main/install.sh | sh
set -eu
REPO="mi4uu/graj-z-ejaj-ala-niewszczepionke"
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) ASSET=graj-mcp-macos-arm64 ;;
  Darwin-x86_64) ASSET=graj-mcp-macos-x64 ;;
  Linux-x86_64) ASSET=graj-mcp-linux-x64 ;;
  Linux-aarch64) ASSET=graj-mcp-linux-arm64 ;;
  *) echo "Nieobslugiwany system / unsupported: $(uname -s) $(uname -m)"; exit 1 ;;
esac
TMP="$(mktemp -d)"
echo "Pobieram / downloading $ASSET ..."
curl -fsSL -o "$TMP/graj-mcp" "https://github.com/$REPO/releases/latest/download/$ASSET"
chmod +x "$TMP/graj-mcp"
# Downloaded with curl, so macOS Gatekeeper does not quarantine it.
"$TMP/graj-mcp" install </dev/tty
rm -rf "$TMP"
