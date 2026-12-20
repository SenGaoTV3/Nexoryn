import type { Snapshot } from '../shared/state';
import type { Theme } from './types';
let previous = '';
export function paint(t: Theme, profile: string) {
  const root = document.documentElement;
  const key = JSON.stringify([t, profile]);
  if (previous === key) return;
  previous = key;
  const light = profile !== 'balanced' || t.preset === 'minimal';
  root.dataset.theme = t.preset;
  root.dataset.profile = profile;
  root.dataset.motion = light ? 'none' : t.motion;
  const tokens: Record<string, string> = {
    'color-accent': t.accent,
    'color-primary': t.text,
    'glass-ink': t.neutral ? '#000000' : t.background,
    'glass-border': t.border + '%',
    blur: (light ? 0 : t.blur) + 'px',
    curve: t.radius + 'px',
    'bar-h': t.height + 'px',
    inset: t.margin + 'px',
    'dock-w': t.dockWidth + 'px',
    'app-icon': t.icon + 'px',
    'island-w': t.island + 'px',
    motion: String(100 / t.speed),
    'widget-scale': String(t.widgetScale / 100),
    'widget-opacity': String(t.widgetOpacity / 100),
    shadow: !light && t.shadow ? '0 6px 16px #0004' : 'none',
  };
  for (const [name, value] of Object.entries(tokens)) root.style.setProperty('--' + name, value);
}
export function applyTheme(c: Snapshot['config'], profile = c.desktop.profile) {
  paint(c.desktop.theme, profile);
  const root = document.documentElement;
  root.style.setProperty('--font', c.appearance.font);
  root.style.setProperty('--opacity', String(c.appearance.opacity / 100));
  root.style.setProperty('--size', c.appearance.fontSize + 'px');
}
