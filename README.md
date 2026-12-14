# AGY Codex HUD

[English](README.en.md) · [Agent HUD 上游说明](README.upstream.zh-CN.md)

基于 [Agent HUD Open](https://github.com/jazzenchen/agent-hud-open) 的桌面软件。保留原生窗口、系统托盘和悬浮面板，在软件内显示你从 Codex 或 Antigravity 交出去的 MCP 任务。

**v0.3.1 Windows x64 预览版**　[EXE](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/AGY-CODEX-HUD-v0.3.1-windows-x64-setup.exe) · [ZIP](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/AGY-CODEX-HUD-v0.3.1-windows-x64.zip) · [SHA-256](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases/download/agy-codex-hud-v0.3.1/SHA256SUMS.txt)

修复了 Windows 手机收件箱测试和 macOS、Linux 上的 Cursor 日志路径。安装程序未签名，ZIP 内含同一安装程序和许可文件。

**双向纸飞机**　MCP 任务发出时起飞，完成时飞回，失败、超时或取消时落下。执行期间蓝色虚线流向 Antigravity，绿色虚线流向 Codex。可在「设置 → 显示 → 智能体互发消息」开关动画。减少动态效果时只显示信封。

## Windows 安装

从 [GitHub Releases](https://github.com/xiaosunsun1104/AGY-CODEX-HUD/releases) 下载 Windows x64 安装程序并运行。启动 **AGY Codex HUD** 后，在 **设置 → Agents** 查看 **MCP 协作任务**。悬浮面板上也会显示有记录的方向。

| 方向 | 状态来源 |
| --- | --- |
| Antigravity → Codex | [CODEX-MCP-FOR-AGY v0.3.0](https://github.com/xiaosunsun1104/CODEX-MCP-FOR-AGY/releases/tag/v0.3.0) 的任务状态文件。插件已有状态目录时，软件直接读取；也可以在设置里的协作任务区域点击「连接 Codex 任务状态」，然后重载 Antigravity 插件。 |
| Codex → Antigravity | [AGY-MCP-FOR-CODEX](https://github.com/xiaosunsun1104/AGY-MCP-FOR-CODEX) 的本地任务状态。默认读取 `~/.agy-mcp-for-codex`，也可通过 `BRIDGE_STATE_DIRECTORY` 指向已有状态目录。 |

面板显示任务阶段、耗时和可用的测试与补丁状态。补丁仍在各自的 MCP 里审阅。程序读取元数据，连接 Codex 状态时仅在用户点击后给已安装插件添加状态目录配置。运行记录长期未刷新会显示为状态未知。

本应用使用独立的 Windows 安装标识和 `~/.agy-codex-hud` 数据目录。两个 MCP 继续独立安装，也可单独使用。Windows x64 是当前验证目标。

[iPhone 和 Apple Watch 使用指南](docs/phone-watch.md)介绍了配对看用量，以及用快捷指令听写任务并派发给 Windows 上的 Codex。

## 构建

需要 Node.js 24、pnpm、Bun、Rust 和 [Tauri Windows 构建依赖](https://v2.tauri.app/start/prerequisites/)。在 Windows 上运行：

```powershell
pnpm install --frozen-lockfile
pnpm run build:windows -- --bundle
```

安装包输出到 `target/release/bundle/nsis`。参见 [上游英文说明](README.upstream.md) 和 [许可证](LICENSE)。
