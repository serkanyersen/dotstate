#!/usr/bin/env bash
set -euo pipefail

version=$(grep '^version = ' Cargo.toml | head -1 | sed 's/.*"\(.*\)"/\1/')
echo "📦 dotstate v$version"

echo "🔒 Syncing the dotstate version in Cargo.lock..."
cargo update --workspace

echo "❄️  Updating flake.lock..."
nix flake update

echo "🔨 Building..."
nix build

echo "✅ Done — result at ./result ($(./result/bin/dotstate --version))"
