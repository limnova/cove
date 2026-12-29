export type ToastTone = 'success' | 'info' | 'error';

export interface ToastItem {
  id: number;
  message: string;
  tone: ToastTone;
}

export const toasts = $state<ToastItem[]>([]);

const LIFETIME_MS = 4200;
let sequence = 0;

/** Show a transient confirmation. Errors stay long enough to be read. */
export function toast(message: string, tone: ToastTone = 'success') {
  const id = ++sequence;
  toasts.push({ id, message, tone });
  setTimeout(() => dismiss(id), tone === 'error' ? LIFETIME_MS * 2 : LIFETIME_MS);
}

export function dismiss(id: number) {
  const index = toasts.findIndex((item) => item.id === id);
  if (index >= 0) toasts.splice(index, 1);
}
