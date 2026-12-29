/** Svelte JS transitions run outside CSS, so they must opt out of motion explicitly. */
export function motionMs(duration: number): number {
  if (typeof window === 'undefined' || typeof window.matchMedia !== 'function') return duration;
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : duration;
}
