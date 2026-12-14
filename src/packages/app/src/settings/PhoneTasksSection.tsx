import { useCallback, useEffect, useState } from "react";
import { Menu, SmallButton, ToggleRow } from "./SettingsControls";
import { TextInput } from "./SettingsFields";
import {
  Notice,
  Pill,
  Row,
  Section,
  useText,
  type SettingsPaneProps,
} from "./SettingsPrimitives";

type InboxSettings = {
  directory: string | null;
  project: string | null;
  automatic: boolean;
};

type Note = {
  id: string;
  text?: string;
  result?: { state: string; reason?: string };
};

type Inbox = {
  settings: InboxSettings;
  projects: string[];
  notes: Note[];
  warning?: string;
};
type Props = Pick<SettingsPaneProps, "action" | "snapshot" | "active">;

export function PhoneTasksSection({ action, snapshot, active }: Props) {
  const tr = useText(snapshot);
  const [status, setStatus] = useState<Inbox | null>(null);
  const [draft, setDraft] = useState<InboxSettings | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [text, setText] = useState("");
  const [sent, setSent] = useState(false);
  const call = useCallback(
    (operation: string, args: Record<string, unknown> = {}) =>
      action("phone_tasks", { operation, ...args }),
    [action],
  );
  const read = useCallback(async () => {
    try {
      setStatus((await call("status")) as Inbox);
    } catch (failure) {
      setError(String(failure));
    }
  }, [call]);
  useEffect(() => {
    if (!active || busy) return;
    void read();
    const timer = window.setInterval(() => void read(), 5_000);
    return () => window.clearInterval(timer);
  }, [active, busy, read]);

  const title = tr(
    "iPhone and Apple Watch tasks",
    "iPhone 和 Apple Watch 任务",
  );
  const settings = draft ?? status?.settings;
  if (!settings || !status) {
    return (
      <Section title={title}>
        {error ? (
          <Notice tone="error">{error}</Notice>
        ) : (
          <Row title={tr("Loading…", "正在读取…")} />
        )}
      </Section>
    );
  }
  const folderLabel = tr("Synced inbox folder", "同步收件目录");
  const projectLabel = tr("Codex destination", "Codex 接收项目");
  const projectKey = (project: string) =>
    project === "" ? "isolated" : "project:" + project;
  const projects: [string, string][] = status.projects.map((project) => [
    projectKey(project),
    project || tr("New session without a project", "新建独立会话"),
  ]);
  const perform = async (operation: string, args: Record<string, unknown>) => {
    setBusy(true);
    setError(null);
    try {
      const result = (await call(operation, args)) as Note["result"];
      if (operation === "save") setDraft(null);
      if (operation === "compose") {
        if (result?.state !== "started") {
          throw new Error(
            result?.reason ??
              tr(
                "Check Codex before sending again.",
                "请先检查 Codex，再决定是否重发。",
              ),
          );
        }
        setText("");
        setSent(true);
      }
      await read();
    } catch (failure) {
      setError(String(failure));
    } finally {
      setBusy(false);
    }
  };
  return (
    <>
      <Section title={tr("New Codex task", "新建 Codex 任务")}>
        <Row
          title={tr("Task description", "任务内容")}
          subtitle={tr(
            "Type here or press Win+H to dictate.",
            "在这里输入，或按 Win+H 使用 Windows 听写。",
          )}
          below={
            <textarea
              aria-label={tr("Task description", "任务内容")}
              className="w-full resize-y rounded-md border bg-transparent p-2 text-sm"
              rows={3}
              maxLength={8192}
              value={text}
              disabled={busy}
              onChange={(event) => {
                setText(event.target.value);
                setSent(false);
              }}
            />
          }
        >
          <SmallButton
            disabled={
              busy ||
              status.settings.project === null ||
              !text.trim() ||
              draft !== null
            }
            onClick={() => void perform("compose", { text })}
          >
            {tr("Send to Codex", "派发给 Codex")}
          </SmallButton>
        </Row>
        {sent && (
          <Row
            title={tr(
              "A new Codex session was started.",
              "已启动新的 Codex 会话。",
            )}
          />
        )}
      </Section>
      <Section
        title={title}
        footer={
          <a
            href="https://github.com/xiaosunsun1104/AGY-CODEX-HUD/blob/main/docs/phone-watch.md"
            target="_blank"
            rel="noreferrer"
          >
            {tr("Set up the Apple Shortcut", "设置 Apple 快捷指令")}
          </a>
        }
      >
        <Row
          title={folderLabel}
          subtitle={tr(
            "Paste the Windows path of the iCloud Drive shortcut folder.",
            "填入快捷指令保存任务的 iCloud Drive 文件夹在 Windows 上的路径。",
          )}
        >
          <TextInput
            label={folderLabel}
            value={settings.directory ?? ""}
            change={(directory) => setDraft({ ...settings, directory })}
            width="min(280px, 34vw)"
            disabled={busy}
          />
        </Row>
        <Row
          title={projectLabel}
          subtitle={tr(
            "Each task opens a new Codex session.",
            "每条任务都会打开一个新的 Codex 会话。",
          )}
        >
          <Menu
            label={projectLabel}
            value={
              settings.project === null ? "" : projectKey(settings.project)
            }
            placeholder={tr("Choose a project", "选择项目")}
            options={projects}
            change={(key) =>
              setDraft({
                ...settings,
                project: key === "isolated" ? "" : key.slice("project:".length),
              })
            }
            width={250}
            disabled={busy || !projects.length}
          />
        </Row>
        <ToggleRow
          title={tr("Send new notes automatically", "自动派发新任务")}
          subtitle={tr(
            "Anyone who can write to this folder can queue a task when this is enabled.",
            "开启后，能写入此目录的人都可以向选定的 Codex 项目提交任务。",
          )}
          checked={settings.automatic}
          change={(automatic) => setDraft({ ...settings, automatic })}
          disabled={busy}
        />
        <Row title={tr("Inbox settings", "收件设置")}>
          <SmallButton
            disabled={busy || draft === null}
            onClick={() =>
              void perform("save", {
                settings: {
                  ...settings,
                  directory: settings.directory?.trim() || null,
                },
              })
            }
          >
            {tr("Save", "保存")}
          </SmallButton>
        </Row>
        {error && <Notice tone="error">{error}</Notice>}
      </Section>
      {status.settings.directory && (
        <Section title={tr("Recent phone tasks", "最近收到的任务")}>
          {status.warning && <Notice tone="error">{status.warning}</Notice>}
          {!status.warning && status.notes.length === 0 && (
            <Row
              title={tr(
                "Waiting for a note from Shortcuts.",
                "等待快捷指令写入任务。",
              )}
            />
          )}
          {status.notes.map(({ id, text, result }) => (
            <Row key={id} title={text || id} detail={result?.reason}>
              {result ? (
                <Pill>
                  {result.state === "started"
                    ? tr("Started", "已启动")
                    : result.state === "dismissed"
                      ? tr("Dismissed", "已忽略")
                      : result.state === "refused"
                        ? tr("Refused", "未派发")
                        : tr("Check Codex", "请到 Codex 核实")}
                </Pill>
              ) : (
                <>
                  <SmallButton
                    disabled={busy}
                    onClick={() => void perform("dismiss", { id })}
                  >
                    {tr("Dismiss", "忽略")}
                  </SmallButton>
                  <SmallButton
                    disabled={busy || status.settings.project === null}
                    onClick={() => void perform("deliver", { id })}
                  >
                    {tr("Send", "派发")}
                  </SmallButton>
                </>
              )}
            </Row>
          ))}
        </Section>
      )}
    </>
  );
}
