#!/bin/bash

# Chakravyuh Claude Desktop Setup Helper

set -e

CHAKRAVYUH_PATH="$( cd "$( dirname "${BASH_SOURCE[0]}" )/.." && pwd )"
MCP_BINARY="$CHAKRAVYUH_PATH/target/release/chakravyuh-mcp"
CONFIG_DIR="$HOME/Library/Application Support/Claude"
CONFIG_FILE="$CONFIG_DIR/claude_desktop_config.json"

echo "🚀 Chakravyuh Claude Desktop Setup"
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

# Create config directory if it doesn't exist
mkdir -p "$CONFIG_DIR"

echo "✅ MCP Server binary ready at: $MCP_BINARY"
echo ""

# Check if config file exists
if [ ! -f "$CONFIG_FILE" ]; then
    echo "Creating Claude Desktop config..."
    cat > "$CONFIG_FILE" << EOF
{
  "mcpServers": {
    "chakravyuh": {
      "command": "$MCP_BINARY",
      "args": [
        "--host", "127.0.0.1",
        "--port", "3000",
        "--daemon-host", "127.0.0.1",
        "--daemon-port", "9090"
      ],
      "disabled": false
    }
  }
}
EOF
    echo "✅ Created config file at: $CONFIG_FILE"
else
    echo "⚠️ Config file already exists at: $CONFIG_FILE"
    echo "Please manually add the following to 'mcpServers' section:"
    echo ""
    echo "  \"chakravyuh\": {"
    echo "    \"command\": \"$MCP_BINARY\","
    echo "    \"args\": ["
    echo "      \"--host\", \"127.0.0.1\","
    echo "      \"--port\", \"3000\","
    echo "      \"--daemon-host\", \"127.0.0.1\","
    echo "      \"--daemon-port\", \"9090\""
    echo "    ],"
    echo "    \"disabled\": false"
    echo "  }"
fi

echo ""
echo "Next steps:"
echo "1. Start the Chakravyuh daemon:"
echo "   ./target/release/chakravyuhd --host 127.0.0.1 --port 9090 --root /tmp/workspace"
echo ""
echo "2. Restart Claude Desktop"
echo ""
echo "3. Create a new conversation and look for Chakravyuh in available tools"
echo ""
echo "✅ Setup complete!"
