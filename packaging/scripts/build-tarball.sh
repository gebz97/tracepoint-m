#!/bin/bash
#
# Tracepoint Build Script
#
# Produces: tracepoint-{version}.tar.gz
#
# Usage:
#   ./packaging/scripts/build-tarball.sh [--skip-build]
#
# Bundle layout:
#   tracepoint-0.1.0/
#   ├── install.sh
#   ├── install.conf
#   ├── bin/tpm-server
#   ├── pg/{bin,lib,share}      (if vendored PG present)
#   ├── bao/bin/bao              (if vendored OpenBao present)
#   ├── rpms/*.rpm               (PG18, OpenBao RPMs if present)
#   └── configs/*.tpl + *.service
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
PACKAGING_DIR="$ROOT_DIR/packaging"
BUILD_DIR="/tmp/tpm-build"

APP_NAME="tracepoint"
APP_VERSION="0.1.0"
SKIP_BUILD=false

for arg in "$@"; do
    case $arg in
        --skip-build) SKIP_BUILD=true ;;
        *) echo "Unknown: $arg"; exit 1 ;;
    esac
done

echo "=== Building Tracepoint $APP_VERSION ==="

# 1. Compile server
if [ "$SKIP_BUILD" = false ]; then
    echo ""
    echo "--- Compiling tpm-server ---"
    cd "$ROOT_DIR"
    cargo build --release --locked -p tpm-server
fi

# 2. Prepare staging
rm -rf "$BUILD_DIR"
TARBALL_NAME="${APP_NAME}-${APP_VERSION}"
STAGING="$BUILD_DIR/$TARBALL_NAME"
mkdir -p "$STAGING"/{bin,configs,rpms}

# 3. Binary
cp "$ROOT_DIR/crates/tpm-server/target/release/tpm-server" "$STAGING/bin/tpm-server"
chmod 0755 "$STAGING/bin/tpm-server"

# 4. Vendored PostgreSQL
if [ -d /opt/tpm/pg ]; then
    echo "--- Bundling PostgreSQL 18 ---"
    mkdir -p "$STAGING/pg"
    cp -a /opt/tpm/pg/bin "$STAGING/pg/"
    cp -a /opt/tpm/pg/lib "$STAGING/pg/"
    cp -a /opt/tpm/pg/share "$STAGING/pg/"
fi

# 5. Vendored OpenBao
if [ -f /opt/tpm/bao/bin/bao ]; then
    echo "--- Bundling OpenBao ---"
    mkdir -p "$STAGING/bao/bin"
    cp /opt/tpm/bao/bin/bao "$STAGING/bao/bin/"
    chmod 0755 "$STAGING/bao/bin/bao"
fi

# 6. Vendored RPMs (PG18, OpenBao)
if [ -d "$PACKAGING_DIR/sources/rpms" ]; then
    echo "--- Bundling vendored RPMs ---"
    cp "$PACKAGING_DIR/sources/rpms/"*.rpm "$STAGING/rpms/" 2>/dev/null || true
fi

# 7. Configs (all templates, service files, nginx)
cp "$PACKAGING_DIR"/configs/*.tpl   "$STAGING/configs/"
cp "$PACKAGING_DIR"/configs/*.service "$STAGING/configs/"
cp "$PACKAGING_DIR"/configs/tpm-tmpfiles.conf "$STAGING/configs/"
cp "$PACKAGING_DIR"/configs/tpm-nginx.conf "$STAGING/configs/"

# 8. Install config
cp "$PACKAGING_DIR/configs/install.conf" "$STAGING/install.conf"

# 9. Installer
cp "$PACKAGING_DIR/scripts/install.sh" "$STAGING/install.sh"
chmod 0755 "$STAGING/install.sh"

# 10. Create tarball
cd "$BUILD_DIR"
tar czf "$ROOT_DIR/${TARBALL_NAME}.tar.gz" "$TARBALL_NAME"
rm -rf "$BUILD_DIR"

echo ""
echo "=== Build complete ==="
echo "Tarball: $ROOT_DIR/${TARBALL_NAME}.tar.gz"
echo ""
echo "To install:"
echo "  tar xzf ${TARBALL_NAME}.tar.gz"
echo "  cd ${TARBALL_NAME}"
echo "  vim install.conf    # edit paths and settings"
echo "  sudo ./install.sh"
