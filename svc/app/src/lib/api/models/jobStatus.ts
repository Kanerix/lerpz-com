// @ts-nocheck

export type JobStatus = typeof JobStatus[keyof typeof JobStatus];


export const JobStatus = {
  in_progress: 'in_progress',
  completed: 'completed',
  failed: 'failed',
  expired: 'expired',
} as const;
