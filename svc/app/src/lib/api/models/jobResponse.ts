// @ts-nocheck
import type { JobSummary } from './jobSummary';

export type JobResponse = JobSummary & {
  /** The result at completion, or null if the job returned no value. */
  result?: unknown;
};
