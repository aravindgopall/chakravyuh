#!/bin/bash

# Start Chakravyuh Daemon for development/testing

set -e

CHAKRAVYUH_PATH="$( cd "$( dirname "${BASH_SOURCE[0]}" )/.." && pwd )"
DAEMON_BINARY="$CHAKRAVYUH_PATH/target/release/chakravyuhd"

# Default values
HOST="127.0.0.1"
PORT="9090"
WORKSPACE="/tmp/chakravyuh-workspace"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --host)
            HOST="$2"
            shift 2
            ;;
        --port)
            PORT="$2"
            shift 2
            ;;
        --root)
            WORKSPACE="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [--host HOST] [--port PORT] [--root WORKSPACE]"
            exit 1
            ;;
    esac
done

# Check if daemon binary exists
if [ ! -f "$DAEMON_BINARY" ]; then
    echo "❌ Daemon binary not found at: $DAEMON_BINARY"
    echo "Building chakravyuhd..."
    cd "$CHAKRAVYUH_PATH"
    cargo build --release -p chakravyuhd
    echo "✅ Build complete!"
fi

# Create workspace directory if it doesn't exist
mkdir -p "$WORKSPACE"

echo "🚀 Starting Chakravyuh Daemon"
echo "============================"
echo "Host:      $HOST"
echo "Port:      $PORT"
echo "Workspace: $WORKSPACE"
echo ""

# Run the daemon
exec "$DAEMON_BINARY" --host "$HOST" --port "$PORT" --root "$WORKSPACE"
