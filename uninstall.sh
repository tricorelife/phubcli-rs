#!/usr/bin/env bash
set -e

echo "▶ Removing phub-cli..."
rm -f /usr/local/bin/phub-cli
rm -rf /usr/local/share/phub-cli

echo "✅ phub-cli uninstalled"
