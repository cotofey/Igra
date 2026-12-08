#!/bin/bash
set -e
cd "$(dirname "$0")/dist"
V=$(date +%s)
sed -i "s|'bashenki3d_bg.wasm', import.meta.url|'bashenki3d_bg.wasm?v=$V', import.meta.url|" bashenki3d.js
sed -i "s|import('./bashenki3d.js?v=[0-9]*')|import('./bashenki3d.js?v=$V')|" index.html
sed -i "s|fetch('./bashenki3d_bg.wasm?v=[0-9]*', {cache:'reload'})|fetch('./bashenki3d_bg.wasm?v=$V', {cache:'reload'})|" index.html
sed -i "s|fetch('./bashenki3d_bg.wasm')|fetch('./bashenki3d_bg.wasm?v=$V', {cache:'reload'})|" index.html
echo "cache version: $V"
