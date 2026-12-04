# iPhone and Apple Watch on Windows · 手机与手表

## 用量配对

在 Windows 的 AGY Codex HUD 打开 **设置 → 本地网络 → 与配对的手机共享**，创建邀请。让 iPhone 和电脑连到同一个网络，在 iPhone 上的 [Agent HUD](https://apps.apple.com/app/agent-hud/id6812113619) 扫码。Apple Watch 使用同一套配对数据。此入口用于读取电脑上的配额和 Token 用量。邀请五分钟内有效，只能用一次。在公共网络上请保持共享关闭。 [Agent HUD 局域网说明](https://github.com/jazzenchen/agent-hud-open/blob/main/docs/local-network.md)

## 从 iPhone 或 Apple Watch 派任务

在电脑前也可以点 HUD 悬浮面板中的「新建任务」，选好 Codex 接收项目后直接输入。输入框中按 **Win+H** 可用 Windows 听写。

Windows HUD v0.2.0 可从一个同步文件夹接收快捷指令的文字，由电脑上的 Codex 在指定项目开启新会话。iCloud Drive 是下面用的同步方式。

1. 打开 [iCloud for Windows](https://support.apple.com/guide/icloud-windows/view-add-or-remove-icloud-drive-files-icwddbc813bd/icloud)，登录与 iPhone 相同的 Apple 账户并启用 iCloud Drive。在 **iCloud Drive → Shortcuts** 新建私人文件夹 **AGY Codex HUD**。在 Windows 文件资源管理器右键这个文件夹，选「始终保留在此设备上」。 [Apple 的下载设置说明](https://support.apple.com/guide/icloud-windows/keep-icloud-drive-files-downloaded-icw8531ad6b7/icloud)
2. 在 HUD 的 **设置 → 本地网络 → iPhone 和 Apple Watch 任务**，粘贴这个文件夹在 Windows 的完整路径，选择 Codex 接收项目并保存。「新建独立会话」会使用 Codex 的独立任务目录。只有希望文件一到就启动任务时，才打开「自动派发新任务」。默认先在 HUD 看内容，再点「派发」。
3. 在 iPhone 的「快捷指令」新建 **派任务给 Codex**，按下面的顺序添加动作。每个文件只能包含一条任务正文。

   | 动作 | 设置 |
   | --- | --- |
   | 听写文本 | 所用语言设为中文，或换成你常用的语言。 |
   | 格式化日期 | 选择当前日期，自定格式填 **yyyyMMdd-HHmmss-SSS**。 |
   | 设定名称 | 输入对象明确选**听写文本**的魔法变量。名称填 **agy-** 加上**格式化后的日期**魔法变量，再加 **.txt**。 |
   | 存储文件 | 输入选**设定名称**的结果。关闭「询问存储位置」和「覆盖现有文件」，选择 **iCloud Drive → Shortcuts → AGY Codex HUD**。 |

4. 先在 iPhone 跑一次，试着说「只把 README 的用途总结成三句话」。看到 Windows 文件夹里出现 **agy-20261205-143000-123.txt** 这样的文件后，确认 HUD 的任务列表能收到它。接着在快捷指令的详情中启用「在 Apple Watch 上显示」，从手表的快捷指令 App 运行，或用 Siri 说快捷指令的名称。 [Apple Watch 快捷指令说明](https://support.apple.com/guide/shortcuts/run-shortcuts-from-apple-watch-apd5888b0858/ios)

派发成功后，HUD 会显示「已启动」，回复在电脑上的 Codex 会话里。如果想让 Codex 把部分工作交给反重力，可以在任务正文里指明，让电脑上的 **AGY-MCP-FOR-CODEX** 处理委派，双向进度仍在 **设置 → 智能体 → MCP 协作任务**。电脑关机或 HUD 关闭时，请等待下次运行。同步到 Windows 有时需要一点时间。

同名任务只派发一次。如果 HUD 显示「请到 Codex 核实」，先查看是否已经新建了会话，再决定是否从快捷指令重发。使用私人同步文件夹，任务正文会经过你的 iCloud Drive。派发任务由电脑上 Codex 原有的项目和权限配置处理。

## English

For quotas and token usage, go to **Settings → Local Network → Share with paired phones** in AGY Codex HUD, create a one-time QR invitation, and scan it from the [Agent HUD iPhone app](https://apps.apple.com/app/agent-hud/id6812113619) while connected to the same network. Apple Watch uses the paired iPhone's data.

For dictating a task from an iPhone or Apple Watch, enable iCloud Drive on Windows and create a private folder named **AGY Codex HUD** inside iCloud Drive's **Shortcuts** folder. Keep the folder downloaded on Windows. In **Settings → Local Network → iPhone and Apple Watch tasks**, set the folder's Windows path, select the Codex project, and save.

Create an Apple Shortcut with **Dictate Text**, **Format Date** (current date, **yyyyMMdd-HHmmss-SSS**), **Set Name** (use the dictated text as input and the name **agy-** + the formatted date + **.txt**), then **Save File** (the renamed output to the configured folder with Ask Where to Save and Overwrite disabled). Test on the iPhone, then enable **Show on Apple Watch** in the shortcut's details. The PC receives the file when it syncs. [Apple Watch Shortcuts](https://support.apple.com/guide/shortcuts/run-shortcuts-from-apple-watch-apd5888b0858/ios)

Review the note and click **Send** on the PC, or opt in to **Send new notes automatically** in Settings. Every accepted note opens a new session in the chosen destination. Replies remain in Codex. Keep the folder private because any writer can submit notes when automatic delivery is enabled.
