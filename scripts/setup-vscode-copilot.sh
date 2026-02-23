#!/bin/bash

# Chakravyuh VS Code Copilot Setup Helper

set -e

CHAKRAVYUH_PATH="$( cd "$( dirname "${BASH_SOURCE[0]}" )/.." && pwd )"
MCP_BINARY="$CHAKRAVYUH_PATH/target/release/chakravyuh-mcp"
VSCODE_SETTINGS="$HOME/Library/Application Support/Code/User/settings.json"

echo "🚀 Chakravyuh VS Code Copilot Setup"
echo "===================================="
echo ""

# Check if MCP binary exists
if [ ! -f "$MCP_BINARY" ]; then
    echo "❌ MCP binary not found at: $MCP_BINARY"
    echo "Building chakravyuh-mcp..."
    cd "$CHAKRAVYUH_PATH"
    cargo build --release -p chakravyuh-mcp
    echo "✅ Build complete!"
fi

echo ""
echo "✅ MCP Server binary ready at: $MCP_BINARY"
echo ""
echo "To configure VS Code Copilot:"
echo "1. Open VS Code"
echo "2. Press ⌘, (or Cmd+Shift+P > Preferences: Open Settings)"
echo "3. Search for 'MCP Servers' or 'copilot.mcp_servers'"
echo "4. Add the following JSON to settings.json:"
echo ""
echo "{"
echo "  \"copilot.mcp_servers\": {"
echo "    \"chakravyuh\": {"
echo "      \"command\": \"$MCP_BINARY\","
echo "      \"args\": [\"--host\", \"127.0.0.1\", \"--port\", \"3000\"]"
echo "    }"
echo "  }"
echo "}"
echo ""
echo "5. Make sure the Chakravyuh daemon is running:"
echo "   ./target/release/chakravyuhd --port 9090"
echo ""
echo "6. Restart VS Code"
echo ""
echo "✅ Setup complete! Chakravyuh tools should now be available in Copilot."
