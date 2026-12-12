import {
  useEffect,
  useLayoutEffect,
  useState,
  type ComponentProps,
} from "react";
import type { BridgeTasksSnapshot } from "../BridgeJobs";
import { bridgeFlight, BridgeTracker } from "./bridge-tracker";
import { FlightLayer } from "./FlightLayer";
import { dockEnds, notchEnds } from "./flight-ends";
import { notchStage } from "./flight-route";
import type { HUDFlightCommand } from "./flight-queue";

type Props = Omit<ComponentProps<typeof FlightLayer>, "flights" | "onHeld"> & {
  read: () => Promise<BridgeTasksSnapshot>;
};
type Lanes = ReturnType<BridgeTracker["update"]>["lanes"];

export function BridgeFlights({ read, ...stage }: Props) {
  const [commands, setCommands] = useState<HUDFlightCommand[]>([]);
  const [lanes, setLanes] = useState<Lanes>([]);
  const [paths, setPaths] = useState<string[]>([]);
  useEffect(() => {
    const tracker = new BridgeTracker();
    let disposed = false;
    let sequence = 0;
    let timer: ReturnType<typeof setTimeout>;
    async function poll() {
      let delay = 2500;
      try {
        const snapshot = await read();
        if (disposed) return;
        const batch = tracker.update(snapshot);
        if (batch.lanes.length) delay = 1200;
        setLanes((old) =>
          old.join() === batch.lanes.join() ? old : batch.lanes,
        );
        if (batch.flights.length) {
          const at = performance.now();
          setCommands(
            batch.flights.map((flight) => ({
              flight,
              at,
              sequence: ++sequence,
            })),
          );
        }
      } catch {
        if (!disposed) setLanes([]);
      } finally {
        if (!disposed) timer = setTimeout(poll, delay);
      }
    }
    void poll();
    return () => {
      disposed = true;
      clearTimeout(timer);
    };
  }, [read]);

  const { scene, strip, mode, edge, places, light, reduceMotion } = stage;
  useLayoutEffect(() => {
    const root = scene.current;
    if (!root || !lanes.length || reduceMotion) return;
    function measure() {
      const next = lanes.map((target, index) => {
        const flight = bridgeFlight(target);
        const { start, end } = (
          mode === "notch"
            ? notchEnds(notchStage(strip), flight, places)
            : dockEnds(root!, flight, strip, edge, places)
        ).ends;
        const horizontal = edge === "top" || edge === "bottom";
        const bend =
          (edge === "bottom" || edge === "right" ? -1 : 1) * (32 + index * 28);
        const x = (start.x + end.x) / 2 + (horizontal ? 0 : bend);
        const y = (start.y + end.y) / 2 + (horizontal ? bend : 0);
        return `M${start.x},${start.y} Q${x},${y} ${end.x},${end.y}`;
      });
      setPaths((old) => (old.join() === next.join() ? old : next));
    }
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(root);
    return () => observer.disconnect();
  }, [lanes, scene, strip, mode, edge, places, reduceMotion]);

  return (
    <>
      {!!lanes.length && !reduceMotion && (
        <svg
          className="hud-flight"
          aria-hidden="true"
          width="100%"
          height="100%"
          style={{
            position: "absolute",
            inset: 0,
            pointerEvents: "none",
            zIndex: 5,
          }}
        >
          {paths.map((d, i) => (
            <path
              key={lanes[i]}
              d={d}
              fill="none"
              strokeWidth="2"
              strokeLinecap="round"
              style={{ filter: "drop-shadow(0 1px 2px #0008)" }}
              stroke={
                lanes[i] === "codex"
                  ? light
                    ? "#00785b"
                    : "#57e6bb"
                  : light
                    ? "#245ad0"
                    : "#85bcff"
              }
              strokeDasharray="4 7"
            >
              <animate
                attributeName="stroke-dashoffset"
                from="0"
                to="-11"
                dur="0.48s"
                repeatCount="indefinite"
              />
            </path>
          ))}
        </svg>
      )}
      <FlightLayer {...stage} flights={commands} onHeld={() => {}} />
    </>
  );
}
