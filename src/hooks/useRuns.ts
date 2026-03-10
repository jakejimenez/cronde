import { useState, useCallback } from "react";
import type { Run, RunOutput } from "../lib/types";
import * as api from "../lib/invoke";

export function useRuns(jobId: string | null) {
  const [runs, setRuns] = useState<Run[]>([]);
  const [loading, setLoading] = useState(false);

  const refresh = useCallback(async () => {
    if (!jobId) return;
    setLoading(true);
    try {
      const data = await api.getJobRuns(jobId);
      setRuns(data);
    } catch {
      setRuns([]);
    } finally {
      setLoading(false);
    }
  }, [jobId]);

  const getOutput = useCallback(async (runId: string): Promise<RunOutput | null> => {
    try {
      return await api.getRunOutput(runId);
    } catch {
      return null;
    }
  }, []);

  const cancel = useCallback(
    async (runId: string) => {
      await api.cancelRun(runId);
      await refresh();
    },
    [refresh]
  );

  return { runs, loading, refresh, getOutput, cancel };
}
