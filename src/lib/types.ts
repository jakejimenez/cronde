export interface Job {
  id: string;
  name: string;
  prompt: string;
  cron_expression: string;
  working_directory: string;
  enabled: boolean;
  recurring: boolean;
  max_timeout_secs: number | null;
  claude_flags: string | null;
  catch_up_on_wake: boolean;
  notify_on_fail: boolean;
  allow_parallel: boolean;
  last_scheduled_fire: string | null;
  last_completed_at: string | null;
  source: string;
  created_at: string;
  updated_at: string;
}

export interface JobWithStatus {
  job: Job;
  next_fire_time: string | null;
  last_run_status: string | null;
  active_run_count: number;
}

export interface Run {
  id: string;
  job_id: string;
  scheduled_fire_time: string | null;
  started_at: string;
  finished_at: string | null;
  exit_code: number | null;
  status: string;
  is_catchup: boolean;
  missed_intervals: number | null;
  is_manual: boolean;
  stdout_path: string | null;
  stderr_path: string | null;
  output_preview: string | null;
  pid: number | null;
  created_at: string;
}

export interface RunOutput {
  run: Run;
  stdout: string;
  stderr: string;
}

export interface CreateJobRequest {
  name: string;
  prompt: string;
  cron_expression: string;
  working_directory: string;
  recurring?: boolean;
  max_timeout_secs?: number | null;
  claude_flags?: string | null;
  catch_up_on_wake?: boolean;
  notify_on_fail?: boolean;
  allow_parallel?: boolean;
  source?: string;
}

export interface UpdateJobRequest {
  name?: string;
  prompt?: string;
  cron_expression?: string;
  working_directory?: string;
  recurring?: boolean;
  max_timeout_secs?: number | null;
  claude_flags?: string | null;
  catch_up_on_wake?: boolean;
  notify_on_fail?: boolean;
  allow_parallel?: boolean;
}

export interface SchedulerStatus {
  running_count: number;
  enabled_count: number;
  next_fire: string | null;
}
