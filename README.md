# Unity MCP Server for Zed

This extension connects [Zed's Agent Panel](https://zed.dev/docs/ai/overview) to the Unity Editor through [MCP for Unity](https://github.com/CoplayDev/unity-mcp), an open-source Model Context Protocol server for Unity.

It starts the server over stdio with `uvx`:

```sh
uvx --from mcpforunityserver mcp-for-unity --transport stdio
```

Once connected, the agent can create and edit scenes and GameObjects, modify C# scripts and assets, run tests, and inspect the Unity Editor state.

## Requirements

- [Unity](https://unity.com) 2021.3 LTS or newer
- The [MCP for Unity](https://github.com/CoplayDev/unity-mcp) package installed in your Unity project
- Python 3.10+ and [`uv`](https://docs.astral.sh/uv/getting-started/installation/) so `uvx` is available
- Zed with MCP server extension support

## Setup

### 1. Install the Unity package

In Unity, open **Window → Package Manager**, click **+**, choose **Add package from git URL…**, and enter:

```
https://github.com/CoplayDev/unity-mcp.git?path=/MCPForUnity#main
```

Or install from OpenUPM:

```sh
openupm add com.coplaydev.unity-mcp
```

### 2. Install `uv`

```sh
# macOS / Linux
curl -LsSf https://astral.sh/uv/install.sh | sh
```

```powershell
# Windows
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
```

Make sure `uvx --version` works in a terminal.

### 3. Install this extension in Zed

For local development, open the command palette and run **`zed: install dev extension`**, then select this directory. Once published, it can be installed from **Zed → Extensions**.

### 4. Connect Unity

Open your Unity project and keep the Unity Editor running. The server connects to Unity automatically; you can check the bridge status in **Window → MCP for Unity** inside Unity.

In Zed, open **Settings → AI → MCP Servers** and enable **Unity MCP**. Then ask the agent to do something in Unity, for example:

> Create a cube at the origin and add a Rigidbody.

The first launch downloads the server package via `uvx`, so the first start may take a little longer.

## Settings

All settings are optional. Configure them under `context_servers.mcp-server-unity.settings` in your Zed `settings.json`:

```json
{
  "context_servers": {
    "mcp-server-unity": {
      "settings": {
        "uvx_path": "/home/you/.local/bin/uvx",
        "default_instance": "MyUnityProject",
        "server_source": "mcpforunityserver==10.3.0",
        "env": {
          "UNITY_MCP_SKIP_STARTUP_CONNECT": "0"
        }
      }
    }
  }
}
```

| Setting | Description |
| --- | --- |
| `uvx_path` | Absolute path to the `uvx` executable. Leave unset to use `uvx` from `PATH`. Set this if Zed cannot find `uvx`. |
| `default_instance` | Default Unity instance to target: project name, hash, or `Name@hash`. Useful when several Unity editors are open. Passed as `--default-instance`. |
| `server_source` | Source passed to `uvx --from`. Defaults to `mcpforunityserver`. Useful for pinning a version (e.g. `mcpforunityserver==10.3.0`), using the [GitHub source](https://github.com/CoplayDev/unity-mcp) (`git+https://github.com/CoplayDev/unity-mcp@v10.3.0#subdirectory=Server`), or a local server directory. |
| `env` | Extra environment variables for the server process, such as `UNITY_MCP_SKIP_STARTUP_CONNECT`, `DISABLE_TELEMETRY`, or `UNITY_MCP_LOG_DIR`. |

Zed imports your login shell environment and passes it to the server, so environment variables exported in your shell profile also work.

## Using HTTP instead

This extension launches the server over stdio. If you prefer to run the Unity MCP server in HTTP mode yourself:

```sh
uvx --from mcpforunityserver mcp-for-unity --transport http --http-url http://localhost:8080
```

Then add a remote MCP server in Zed (**Settings → AI → MCP Servers → Add Server → Add Remote Server**) with the URL `http://localhost:8080/mcp`, or add it to `settings.json`:

```json
{
  "context_servers": {
    "unity-mcp-http": {
      "url": "http://localhost:8080/mcp"
    }
  }
}
```

## Troubleshooting

- **Server shows an error about `uvx`**: install `uv` and make sure `uvx --version` succeeds. If Zed still cannot find it, set `uvx_path` to its absolute path (`which uvx` on macOS/Linux, `where uvx` on Windows).
- **Server starts but no Unity instances are found**: make sure the Unity project with the MCP for Unity package is open, and that the bridge is running in **Window → MCP for Unity**.
- **Check logs**: Zed logs appear via **`zed: open log`**. The Unity MCP server writes rotating logs to `%LOCALAPPDATA%\UnityMCP\Logs` on Windows, `~/Library/Application Support/UnityMCP/Logs` on macOS, and `${XDG_STATE_HOME:-~/.local/state}/UnityMCP/Logs` on Linux. Override this with `UNITY_MCP_LOG_DIR` in `env`.
- **Different server version**: set `server_source` to a pinned PyPI version or the git source URL.

## Development

This extension is written in Rust and compiled to WebAssembly (`wasm32-wasip2`) using [`zed_extension_api`](https://crates.io/crates/zed_extension_api).

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cargo test
```

To test locally, run **`zed: install dev extension`** and select this repository's directory.

## License

MIT
