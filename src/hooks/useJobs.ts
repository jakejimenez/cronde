import { useState, useEffect, useCallback } from "react";
import type { JobWithStatus, CreateJobRequest, UpdateJobRequest } from "../lib/types";
import * as api from "../lib/invoke";

export function useJobs() {
  const [jobs, setJobs] = useState<JobWithStatus[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await api.listJobs();
      setJobs(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const create = useCallback(
    async (req: CreateJobRequest) => {
      await api.createJob(req);
      await refresh();
    },
    [refresh]
  );

  const update = useCallback(
    async (id: string, req: UpdateJobRequest) => {
      await api.updateJob(id, req);
      await refresh();
    },
    [refresh]
  );

  const remove = useCallback(
    async (id: string) => {
      await api.deleteJob(id);
      await refresh();
    },
    [refresh]
  );

  const toggle = useCallback(
    async (id: string, enabled: boolean) => {
      await api.toggleJob(id, enabled);
      await refresh();
    },
    [refresh]
  );

  const runNow = useCallback(
    async (id: string) => {
      await api.runJobNow(id);
      await refresh();
    },
    [refresh]
  );

  return { jobs, loading, error, refresh, create, update, remove, toggle, runNow };
}
