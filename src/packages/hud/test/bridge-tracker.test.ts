import { test } from "node:test";
import assert from "node:assert/strict";
import { BridgeTracker } from "../src/scene/bridge-tracker.ts";
import type { BridgeTasksSnapshot } from "../src/BridgeJobs";

const job = (status: string, id = "1", stale = false, finishedMs = 0) => ({
  id,
  status,
  stale,
  finishedMs,
  kind: "review",
});
const snapshot = (
  codex: ReturnType<typeof job>[],
  antigravity: ReturnType<typeof job>[] = [],
): BridgeTasksSnapshot => ({
  codex: { state: "ready", jobs: codex },
  antigravity: { state: "ready", jobs: antigravity },
  connectCodex: false,
});

test("independent lanes, no repeats on heartbeat, reverse flights on completion", () => {
  const tracker = new BridgeTracker();
  const both = (status: string) =>
    tracker.update(snapshot([job(status)], [job(status)]));
  const start = both("running");
  assert.deepEqual(start.lanes, ["codex", "antigravity"]);
  assert.deepEqual(
    start.flights.map((f) => [f.from, f.to]),
    [
      ["antigravity", "codex"],
      ["codex", "antigravity"],
    ],
  );
  assert.equal(both("running").flights.length, 0);
  const end = both("completed");
  assert.deepEqual(end.lanes, []);
  assert.deepEqual(
    end.flights.map((f) => [f.from, f.to]),
    [
      ["codex", "antigravity"],
      ["antigravity", "codex"],
    ],
  );
  assert.equal(both("completed").flights.length, 0);
});
test("no historical replay and short jobs get both legs", () => {
  const tracker = new BridgeTracker();
  assert.equal(tracker.update(snapshot([job("completed")])).flights.length, 0);
  const fast = snapshot([], [job("completed", "2", false, Date.now())]);
  assert.equal(tracker.update(fast).flights.length, 2);
  assert.equal(tracker.update(fast).flights.length, 0);
});
test("stale or missing data clears trails without inventing a result", () => {
  const tracker = new BridgeTracker();
  tracker.update(snapshot([job("running")]));
  for (const jobs of [[], [job("running", "1", true)]]) {
    assert.deepEqual(tracker.update(snapshot(jobs)), {
      flights: [],
      lanes: [],
    });
  }
  assert.equal(tracker.update(snapshot([job("running")])).flights.length, 0);
});
test("cancellation, failures and timeouts fall, parallel tasks share a trail", () => {
  for (const status of ["cancelled", "failed", "timeout", "timed_out"]) {
    const tracker = new BridgeTracker();
    tracker.update(snapshot([], [job("queued"), job("starting", "2")]));
    const batch = tracker.update(
      snapshot([], [job(status), job("streaming", "2")]),
    );
    assert.deepEqual(batch.lanes, ["antigravity"]);
    assert.equal(batch.flights.length, 1);
    assert.equal(batch.flights[0].falls, true);
  }
});
