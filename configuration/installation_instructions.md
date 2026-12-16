## Requirements

1. **Install the MCP for Unity package in your Unity project.**
   In Unity, open **Window → Package Manager**, click **+**, choose **Add package from git URL…**, and add:

   ```
   https://github.com/CoplayDev/unity-mcp.git?path=/MCPForUnity#main
   ```

   Alternatively, run `openupm add com.coplaydev.unity-mcp` in your project.

   See the [MCP for Unity documentation](https://coplaydev.github.io/unity-mcp/) for other installation options and supported Unity versions.

2. **Install `uv`.** This extension runs the Unity MCP server with `uvx`:

   ```sh
   # macOS / Linux
   curl -LsSf https://astral.sh/uv/install.sh | sh
   ```

   ```powershell
   # Windows
   powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
   ```

3. **Keep the Unity Editor open** with your project loaded and the MCP for Unity bridge running. You can check the connection in **Window → MCP for Unity**.

The first launch of `uvx` downloads the `mcpforunityserver` package and its dependencies, so startup may take a moment.

## Configuration

No settings are required. If Zed cannot find `uvx`, set its absolute path in `context_servers.mcp-server-unity.settings.uvx_path`:

```json
{
  "context_servers": {
    "mcp-server-unity": {
      "settings": {
        "uvx_path": "/absolute/path/to/uvx"
      }
    }
  }
}
```

Other optional settings: `default_instance`, `server_source`, and `env`. See the extension README for details.

To connect to an already-running HTTP instance of the Unity MCP server instead, start it with `uvx --from mcpforunityserver mcp-for-unity --transport http --http-url http://localhost:8080` and add a remote MCP server in Zed with the URL `http://localhost:8080/mcp`.
