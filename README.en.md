# AGY Codex HUD

[简体中文](README.md) · [Upstream Agent HUD README](README.upstream.md)

A native desktop fork of [Agent HUD Open](https://github.com/jazzenchen/agent-hud-open). The tray, floating HUD, and settings are kept, with two new lanes for your local MCP bridge jobs.

**v0.3.1 Windows x64 preview** · [EXE](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/AGY-CODEX-HUD-v0.3.1-windows-x64-setup.exe) · [ZIP](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/AGY-CODEX-HUD-v0.3.1-windows-x64.zip) · [SHA-256](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/SHA256SUMS.txt)

Fixes the Windows phone inbox test fixtures and Cursor log paths on macOS and Linux. The ZIP includes the same unsigned installer and license files.

**paper planes** fly out on MCP dispatch, return on completion and fall on failure, timeout or cancellation. Animated dashes flow toward Antigravity in blue and Codex in green. Toggle in Settings → Display → Agent messages in flight. Reduced motion shows envelopes.

Download the Windows x64 installer from [GitHub Releases](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases). Open **Settings → Agents → MCP collaboration tasks**. The floating HUD also shows recent tasks.

- **Antigravity → Codex** reads the status exported by [CODEX-MCP-FOR-AGY v0.3.0](https://github.com/xiaosunsun1104/CODEX-MCP-FOR-AGY/releases/tag/v0.3.0). Use the Connect button if the installed plugin has no status directory yet, then reload the plugin in Antigravity.
- **Codex → Antigravity** reads task metadata from [AGY-MCP-FOR-CODEX](https://github.com/xiaosunsun1104/AGY-MCP-FOR-CODEX). The default directory is `~/.agy-mcp-for-codex`. Set `BRIDGE_STATE_DIRECTORY` to change it.

The dashboard reads metadata. Prompts and patches stay in each MCP's own workflow. This fork uses its own Windows installation identifier and `~/.agy-codex-hud` directory.

[iPhone and Apple Watch setup](docs/phone-watch.md) covers usage pairing and dictating tasks to Codex on Windows.

Build on Windows with `pnpm install --frozen-lockfile` and `pnpm run build:windows -- --bundle`. The installer is written to `target/release/bundle/nsis`. See [LICENSE](LICENSE) and the [upstream build documentation](docs/platform-builds.md).
