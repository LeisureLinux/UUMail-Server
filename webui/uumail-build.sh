#!/usr/bin/env bash
# Build the UUMail WebUI bundle (stalwart-app compatible webui.zip).
set -euo pipefail
cd "$(dirname "$0")"

npm ci
npm run build

mkdir -p .ignore
rm -f .ignore/webui.zip
(cd dist && zip -qr ../.ignore/webui.zip .)
printf 'WebUI bundle written to %s\n' "$PWD/.ignore/webui.zip"
