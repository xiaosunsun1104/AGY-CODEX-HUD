import type { BridgeTasksSnapshot } from "../BridgeJobs";
import type { HUDFlight } from "./flight-queue";

const targets = ["codex", "antigravity"] as const;
type Target = (typeof targets)[number];
const active = new Set([
  "queued",
  "starting",
  "running",
  "streaming",
  "cancelling",
]);
const terminal = new Set([
  "completed",
  "failed",
  "cancelled",
  "timeout",
  "timed_out",
]);

export function bridgeFlight(
  target: Target,
  returning = false,
  falls = false,
): HUDFlight {
  const fromLeft = (target === "antigravity") !== returning;
  return {
    lane: "mcp-" + target,
    from: fromLeft ? "codex" : "antigravity",
    to: fromLeft ? "antigravity" : "codex",
    fromLeft,
    arrives: false,
    falls,
  };
}

// A snapshot may skip the entire running phase of a short job. Only replay
// such a pair if the recorded finish falls inside this observation window.
export class BridgeTracker {
  private seen = new Map<string, "active" | "done">();
  private since = Date.now();

  update(snapshot: BridgeTasksSnapshot, now = Date.now()) {
    const flights: HUDFlight[] = [];
    const lanes: Target[] = [];
    for (const target of targets) {
      const source = snapshot[target];
      if (source.state !== "ready") continue;
      for (const job of source.jobs) {
        if (job.stale) continue;
        const key = target + job.id;
        const previous = this.seen.get(key);
        if (previous === "done") continue;
        if (active.has(job.status)) {
          if (!lanes.includes(target)) lanes.push(target);
          if (!previous) flights.push(bridgeFlight(target));
          this.seen.set(key, "active");
        } else if (terminal.has(job.status)) {
          const recent =
            job.finishedMs != null &&
            job.finishedMs >= Math.max(this.since, now - 10000);
          if (previous || recent) {
            if (!previous) flights.push(bridgeFlight(target));
            flights.push(
              bridgeFlight(target, true, job.status !== "completed"),
            );
          }
          this.seen.set(key, "done");
        }
      }
    }
    while (this.seen.size > 512)
      this.seen.delete(this.seen.keys().next().value!);
    return { lanes, flights };
  }
}
