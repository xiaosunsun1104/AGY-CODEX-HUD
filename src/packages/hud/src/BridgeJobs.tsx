import { useEffect, useState } from "react";
import { ArrowRightLeft } from "lucide-react";
import { Button } from "@agent-hud/ui/components/button";
import { usePanelServices } from "./PanelContext";

interface BridgeJob {
  id: string;
  kind: string;
  status: string;
  phase?: string | null;
  elapsedMs?: number | null;
  testStatus?: string | null;
  patchReady?: boolean | null;
  stale: boolean;
  finishedMs?: number | null;
}
interface BridgeSource {
  state: "ready" | "waiting" | "unavailable";
  jobs: BridgeJob[];
}
export interface BridgeTasksSnapshot {
  codex: BridgeSource;
  antigravity: BridgeSource;
  connectCodex: boolean;
}

const statuses: Record<string, [string, string]> = {
  queued: ["排队", "Queued"],
  starting: ["启动中", "Starting"],
  running: ["运行中", "Running"],
  streaming: ["正在输出", "Streaming"],
  cancelling: ["取消中", "Cancelling"],
  completed: ["已完成", "Completed"],
  failed: ["失败", "Failed"],
  cancelled: ["已取消", "Cancelled"],
  timeout: ["超时", "Timed out"],
  timed_out: ["超时", "Timed out"],
  unknown: ["状态未知", "Status unknown"],
};
const phases: Record<string, [string, string]> = {
  preparing_checkout: ["准备隔离副本", "Preparing checkout"],
  running_codex: ["Codex 正在工作", "Codex at work"],
  collecting_patch: ["整理补丁", "Collecting patch"],
};
const tests: Record<string, [string, string]> = {
  passed: ["测试通过", "Tests passed"],
  failed: ["测试失败", "Tests failed"],
  pending: ["测试待完成", "Tests pending"],
  unverified: ["测试待核实", "Tests unverified"],
};
const kinds: Record<string, [string, string]> = {
  review: ["审阅", "Review"],
  implementation: ["执行", "Implementation"],
  task: ["任务", "Task"],
};

export function BridgeJobs({
  language,
  active = true,
  compact = false,
}: {
  language: string;
  active?: boolean;
  compact?: boolean;
}) {
  const services = usePanelServices();
  const read = services?.bridgeTasks;
  const enable = services?.enableCodexBridge;
  const openSettings = services?.openSettingsPage;
  const [snapshot, setSnapshot] = useState<BridgeTasksSnapshot | null>(null);
  const [unavailable, setUnavailable] = useState(false);
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const zh = language.startsWith("zh");
  const choose = (pair?: [string, string]) => pair?.[zh ? 0 : 1];

  useEffect(() => {
    if (!read || !active) return;
    let current = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const poll = async () => {
      try {
        const answer = await read();
        if (current) {
          setSnapshot(answer);
          setUnavailable(false);
        }
      } catch {
        if (current) setUnavailable(true);
      } finally {
        if (current) timer = setTimeout(() => void poll(), 5000);
      }
    };
    void poll();
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [active, read]);

  if (
    !read ||
    (compact &&
      !openSettings &&
      !snapshot?.codex.jobs.length &&
      !snapshot?.antigravity.jobs.length)
  )
    return null;

  const activate = async () => {
    if (!enable) return;
    setBusy(true);
    try {
      await enable();
      setSnapshot(await read());
      setMessage(
        zh
          ? "已开启。请重载 Antigravity 中的插件并打开新对话。"
          : "Enabled. Reload the plugin in Antigravity and open a new chat.",
      );
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  };

  const lane = (source: BridgeSource | undefined, title: string) => {
    if (compact && !source?.jobs.length) return null;
    return (
      <div style={{ minWidth: 0, display: "grid", gap: 6 }}>
        <strong style={{ fontSize: 12 }}>{title}</strong>
        {source?.jobs.length ? (
          <ul
            style={{
              listStyle: "none",
              margin: 0,
              padding: 0,
              display: "grid",
              gap: 6,
            }}
          >
            {source.jobs.slice(0, compact ? 3 : 8).map((job) => (
              <li
                key={job.id}
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 8,
                  fontSize: 12,
                }}
              >
                <span
                  style={{
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                  }}
                >
                  {choose(kinds[job.kind])} · {job.id.slice(0, 8)}{" "}
                  {job.phase && !job.stale ? choose(phases[job.phase]) : null}
                </span>
                <span style={{ textAlign: "right", flexShrink: 0 }}>
                  {choose(statuses[job.stale ? "unknown" : job.status])}
                  {job.elapsedMs != null &&
                    " · " + Math.floor(job.elapsedMs / 1000) + "s"}
                  {job.testStatus &&
                    tests[job.testStatus] &&
                    " · " + choose(tests[job.testStatus])}
                  {job.patchReady && (zh ? " · 补丁待审阅" : " · Patch ready")}
                </span>
              </li>
            ))}
          </ul>
        ) : (
          <span style={{ opacity: 0.7, fontSize: 12 }}>
            {unavailable || source?.state === "unavailable"
              ? zh
                ? "状态目录暂不可用"
                : "Status source unavailable"
              : source?.state === "waiting"
                ? zh
                  ? "正在等待任务记录"
                  : "Waiting for task records"
                : zh
                  ? "暂无任务"
                  : "No recent tasks"}
          </span>
        )}
      </div>
    );
  };

  return (
    <section
      aria-label={zh ? "MCP 协作任务" : "MCP collaboration tasks"}
      style={{
        padding: compact ? "8px 10px" : "14px 16px",
        display: "grid",
        gap: 10,
        border: compact
          ? undefined
          : "1px solid color-mix(in srgb, currentColor 16%, transparent)",
        borderRadius: 10,
      }}
    >
      <div style={{ display: "flex", alignItems: "center", gap: 7 }}>
        <ArrowRightLeft size={14} aria-hidden="true" />
        <strong style={{ fontSize: 13 }}>
          {zh ? "MCP 协作任务" : "MCP collaboration tasks"}
        </strong>
        {compact && openSettings && (
          <Button
            size="xs"
            variant="secondary"
            onClick={() => openSettings("local-network")}
            style={{ marginLeft: "auto" }}
          >
            {zh ? "新建任务" : "New task"}
          </Button>
        )}
      </div>
      {lane(snapshot?.codex, "Antigravity → Codex")}
      {lane(snapshot?.antigravity, "Codex → Antigravity")}
      {!compact && snapshot?.connectCodex && enable && (
        <div>
          <Button
            size="xs"
            variant="secondary"
            disabled={busy}
            onClick={() => void activate()}
          >
            {zh ? "连接 Codex 任务状态" : "Connect Codex task status"}
          </Button>
        </div>
      )}
      {message && (
        <div role="status" style={{ fontSize: 12 }}>
          {message}
        </div>
      )}
    </section>
  );
}
