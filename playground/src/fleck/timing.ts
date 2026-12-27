export type Clip = {
  title: string;
  loop: boolean;
  frameDurationMs: number;
  frameCount: number;
  frames: { x: number; y: number; w: number; h: number }[];
};
export function frameAt(clip: Clip, elapsed: number) {
  const frame = Math.floor(elapsed / clip.frameDurationMs);
  return clip.loop
    ? frame % clip.frameCount
    : Math.min(frame, clip.frameCount - 1);
}

export function resolveClip(
  clip: string,
  reaction: string | null,
  ambient: string | null,
) {
  if (reaction) return reaction;
  if (
    [
      "idle",
      "teaching",
      "immutable-borrowing",
      "ownership-transfer",
      "mutable-borrowing",
      "memory-allocation",
      "greeting",
      "success",
    ].includes(clip)
  ) {
    return ambient ?? clip;
  }
  return clip;
}
