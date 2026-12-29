export type ToastTone = 'success' | 'info' | 'error';

export interface ToastItem {
  id: number;
  message: string;
  tone: ToastTone;
}

export const toasts = $state<ToastItem[]>([]);

const LIFETIME_MS = 4200;
let sequence = 0;

interface ToastTimer {
  timer: ReturnType<typeof setTimeout> | null;
  remaining: number;
  startedAt: number;
  hovered: boolean;
  focused: boolean;
}

const timers = new Map<number, ToastTimer>();

function held(state: ToastTimer): boolean {
  return state.hovered || state.focused;
}

function startTimer(id: number, state: ToastTimer) {
  state.startedAt = Date.now();
  state.timer = setTimeout(() => dismiss(id), state.remaining);
}

/** Show a transient confirmation. Errors stay long enough to be read. */
export function toast(message: string, tone: ToastTone = 'success') {
  const id = ++sequence;
  toasts.push({ id, message, tone });
  const state: ToastTimer = {
    timer: null,
    remaining: tone === 'error' ? LIFETIME_MS * 2 : LIFETIME_MS,
    startedAt: Date.now(),
    hovered: false,
    focused: false,
  };
  timers.set(id, state);
  startTimer(id, state);
}

/** Pause auto-dismiss while the pointer or keyboard focus rests on a toast. */
export function holdToast(id: number, reason: 'hover' | 'focus', isHeld: boolean) {
  const state = timers.get(id);
  if (!state) return;
  const wasHeld = held(state);
  if (reason === 'hover') state.hovered = isHeld;
  else state.focused = isHeld;
  const nowHeld = held(state);
  if (wasHeld === nowHeld) return;

  if (nowHeld) {
    if (state.timer) {
      clearTimeout(state.timer);
      state.timer = null;
      state.remaining = Math.max(0, state.remaining - (Date.now() - state.startedAt));
    }
  } else if (!state.timer) {
    startTimer(id, state);
  }
}

export function dismiss(id: number) {
  const state = timers.get(id);
  if (state?.timer) clearTimeout(state.timer);
  timers.delete(id);
  const index = toasts.findIndex((item) => item.id === id);
  if (index >= 0) toasts.splice(index, 1);
}
