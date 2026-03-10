import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";

type EventCallback = () => void;

export function useSchedulerEvents(onJobChange: EventCallback) {
  useEffect(() => {
    const unlisten: (() => void)[] = [];

    const events = [
      "job-started",
      "job-completed",
      "job-failed",
      "job-list-changed",
      "scheduler-wake",
    ];

    for (const event of events) {
      listen(event, () => {
        onJobChange();
      }).then((fn) => unlisten.push(fn));
    }

    return () => {
      unlisten.forEach((fn) => fn());
    };
  }, [onJobChange]);
}
