import type { AppState, Binding, Profile } from './types';

function normalize(path: string): string {
  return path.replace(/[\\/]+$/, '').toLowerCase();
}

/** Mirrors `cove_core::binding::resolve`: the deepest ancestor binding wins. */
export function resolveBinding(state: AppState, dir: string): Binding | null {
  const target = normalize(dir);
  let best: Binding | null = null;

  for (const binding of state.bindings) {
    const base = normalize(binding.path);
    const matches = target === base || target.startsWith(`${base}/`) || target.startsWith(`${base}\\`);
    if (matches && (!best || base.length > normalize(best.path).length)) {
      best = binding;
    }
  }

  return best;
}

/** Resolves the profile bound to `dir`, or null when nothing matches or the profile is missing. */
export function resolveProfile(state: AppState, dir: string): Profile | null {
  const binding = resolveBinding(state, dir);
  if (!binding) return null;
  return state.profiles.find((profile) => profile.name === binding.profile) ?? null;
}

export function hostOf(url: string | undefined | null): string {
  if (!url) return '';
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}

export function launchLine(launch: { program: string; args: string[] } | null): string {
  if (!launch) return 'Launch from the app';
  return [launch.program, ...launch.args].join(' ');
}
