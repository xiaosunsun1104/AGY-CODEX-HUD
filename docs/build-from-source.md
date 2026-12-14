# Build from source

**Requirements:** Node.js 24+, pnpm, a current Rust toolchain (1.90+), and [Tauri's prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
git clone https://github.com/xiaosunsun1104/AGY-CODEX-HUD.git
cd AGY-CODEX-HUD
pnpm install --frozen-lockfile
pnpm run check
pnpm run build:windows -- --bundle
```

Run these commands on Windows. The installer is written to `target/release/bundle/nsis`. Linux development hosts can use `build:linux`.

Cargo fetches the workspace’s pinned [Tao dependency](tao-panel-patch.md) on the first build.

**Preview.** This build is checked against the native Swift app, [agent-hud-native-open](https://github.com/jazzenchen/agent-hud-native-open) (formerly agent-hud-open), behavior by behavior, in the [parity ledger](parity/README.md). It does not install client hooks yet, so approvals, questions and most replies stay in each agent's own prompt.

<details>
<summary><strong>Development</strong></summary>

| Command | Purpose |
| --- | --- |
| `pnpm run check` | Build the interface and MCP server, check the platform boundary and the parity ledger, type-check Rust |
| `cargo test --workspace` | Run the Rust tests |
| `pnpm run test:acp` | Run the ACP helper's tests, a Cargo workspace of its own |
| `pnpm run dev` | Run the interface in a browser at `http://127.0.0.1:1420` on live data (run `pnpm run engine:build` first) |
| `pnpm run build:windows` / `build:linux` | Build the app for the system you are on |
| `pnpm --silent run mcp` | Run the MCP server over stdio |

The workspace layout, the MCP client configuration and the other commands are in [development](development.md). Code goes where [Contributing](../CONTRIBUTING.md) says: core computes, the interface displays, and each system's code stays in its own files.

</details>
