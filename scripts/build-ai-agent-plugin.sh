#!/usr/bin/env bash
# Build the AI agent plugin (TypeScript + React + pi-ai) into a standalone ES
# module and publish it to the app's public directory, mirroring the Tianzheng
# vendor plugin flow (`scripts/build-vendor-plugin.sh`).
#
# Outputs (git-ignored):
#   plugins/ai-agent/dist/index.js
#   apps/desktop-ui/public/plugins/ai-agent.js
#   apps/desktop-ui/public/plugins/ai-agent.css
#
# The bundle contains code only; model configuration is written at runtime to
# `<config-dir>/plugins/ai-agent/config.json` and never ships with the app.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
plugin_dir="$root/plugins/ai-agent"
src="$plugin_dir/src/index.ts"
css="$plugin_dir/src/agent.css"
if [[ ! -f "$src" ]]; then
  echo "ai-agent plugin source missing at $src" >&2
  echo "initialize the submodule: git submodule update --init --recursive" >&2
  exit 1
fi
if [[ ! -f "$css" ]]; then
  echo "ai-agent plugin stylesheet missing at $css" >&2
  exit 1
fi
if [[ ! -x "$root/apps/desktop-ui/node_modules/.bin/rolldown" ]]; then
  echo "ai-agent plugin build requires apps/desktop-ui dependencies (run npm ci there)" >&2
  exit 1
fi

node "$plugin_dir/build.mjs"
out="$plugin_dir/dist/index.js"
[[ -s "$out" ]] || { echo "ai-agent plugin bundle is missing or empty: $out" >&2; exit 1; }

# Model configuration is never compiled into the bundle (the old WebView
# localStorage key must not reappear; the config lives in the plugin config file).
if grep -qF -- "yacr.agent.settings" "$out"; then
  echo "ai-agent plugin bundle unexpectedly contains localStorage model settings marker" >&2
  exit 1
fi

public_dir="$root/apps/desktop-ui/public/plugins"
mkdir -p "$public_dir"
cp "$out" "$public_dir/ai-agent.js"
cp "$css" "$public_dir/ai-agent.css"
