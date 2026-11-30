#!/usr/bin/env bash
# Build the UUMail .deb package from a static musl binary and the WebUI bundle.
# Usage: packaging/build-deb.sh <path-to-uumail-binary> <path-to-webui.zip> <output.deb>
set -euo pipefail

BIN="$1"
WEBUI_ZIP="$2"
OUT="$3"
ARCH="${DEB_ARCH:-amd64}"

NAME="uumail"
VERSION="${UUMAIL_VERSION:-26.11.1}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

PKG="$WORK/$NAME"
mkdir -p \
  "$PKG/DEBIAN" \
  "$PKG/usr/bin" \
  "$PKG/usr/lib/uumail" \
  "$PKG/etc/uumail" \
  "$PKG/lib/systemd/system" \
  "$PKG/usr/share/doc/uumail"

install -m 0755 "$BIN" "$PKG/usr/bin/uumail"
install -m 0644 "$WEBUI_ZIP" "$PKG/usr/lib/uumail/webui.zip"
install -m 0644 "$ROOT/resources/systemd/uumail-mail.service" "$PKG/lib/systemd/system/uumail.service"

# Environment file template (STALWART_* env names kept for binary compatibility).
cat > "$PKG/etc/uumail/uumail.env" <<EOF
# UUMail 悠邮 服务环境变量
# WebUI bundle（简体中文 / English）
UUMAIL_WEBUI_URL=file:///usr/lib/uumail/webui.zip

# 详见 README：STALWART_HOSTNAME、STALWART_RECOVERY_ADMIN 等变量仍然兼容。
EOF

cat > "$PKG/usr/share/doc/uumail/copyright" <<EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: UUMail
Source: https://github.com/LeisureLinux/UUMail-Server

Files: *
Copyright: 2020 Stalwart Labs LLC <contact@freelamp.com>
           2026 UUMail contributors
License: AGPL-3.0+
 This program is free software: you can redistribute it and/or modify
 it under the terms of the GNU Affero General Public License as published
 by the Free Software Foundation, either version 3 of the License, or
 (at your option) any later version.
 .
 On Debian systems, the full text of the GNU Affero General Public License
 version 3 can be found in /usr/share/common-licenses/AGPL-3.

Files: LICENSES/MIT.txt
Copyright: 2018 Benjamin Saunders <ben.e.saunders@gmail.com>
License: MIT
EOF

# postinst: create service user and directories, enable service.
cat > "$PKG/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if ! getent passwd uumail >/dev/null 2>&1; then
    adduser --system --group --no-create-home --home /nonexistent \
        --shell /usr/sbin/nologin --gecos "UUMail service" uumail
fi
mkdir -p /var/lib/uumail /var/log/uumail
chown -R uumail:uumail /var/lib/uumail /var/log/uumail /etc/uumail
chmod 0750 /var/lib/uumail /var/log/uumail /etc/uumail
if [ -d /usr/lib/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
    systemctl daemon-reload >/dev/null 2>&1 || true
    systemctl enable uumail.service >/dev/null 2>&1 || true
fi
EOF

# prerm: stop service before removal.
cat > "$PKG/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
if command -v systemctl >/dev/null 2>&1; then
    systemctl stop uumail.service >/dev/null 2>&1 || true
    systemctl disable uumail.service >/dev/null 2>&1 || true
fi
EOF

chmod 0755 "$PKG/DEBIAN/postinst" "$PKG/DEBIAN/prerm"

cat > "$PKG/DEBIAN/control" <<EOF
Package: $NAME
Version: $VERSION
Section: mail
Priority: optional
Architecture: $ARCH
Depends: libc6 (>= 2.28), adduser
Maintainer: UUMail contributors <contact@freelamp.com>
Description: UUMail 悠邮 — 单二进制全栈邮件服务器
 为中小企业构建的邮件与协作服务器，支持 IMAP/JMAP/SMTP/CalDAV/CardDAV/
 WebDAV 与 Exchange 协议族，内置反垃圾邮件、加密与简体中文管理后台。
Homepage: https://github.com/LeisureLinux/UUMail-Server
EOF

dpkg-deb --root-owner-group --build "$PKG" "$OUT"
echo "Built $OUT"
 dpkg-deb --info "$OUT" | head -12
