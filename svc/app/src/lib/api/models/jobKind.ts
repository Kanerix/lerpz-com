// @ts-nocheck

export type JobKind = typeof JobKind[keyof typeof JobKind];


export const JobKind = {
  video_generation: 'video_generation',
} as const;
