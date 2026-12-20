import { invoke } from '@tauri-apps/api/core';
import { icon } from '../shared/icons';
import { change } from '../shared/state';

export function windowTools(id: string) {
  const anchor = document.querySelector<HTMLElement>(
    '#' + id + ' [data-drag], #' + id + ' .serviceHead, #' + id + ' .searchbox',
  );
  if (!anchor) return;
  if (id === 'settings') return;
  if (id === 'launcher') anchor.dataset.drag = '';
  const close = anchor.querySelector<HTMLElement>('[id^="close"]');
  if (!close) return;
  const parent = close.parentElement!;
  for (const [action, label, img] of [
    ['pin', 'Ghim cửa sổ', 'Pin'],
    ['min', 'Thu nhỏ', 'Minus'],
  ] as const) {
    if (action === 'min' && anchor.querySelector('#foldService')) continue;
    const b = document.createElement('button');
    b.className = 'tool panelAction';
    b.setAttribute('aria-label', label);
    b.title = label;
    b.innerHTML = icon(img);
    b.onclick = () => invoke('panel_action', { action });
    parent.insertBefore(b, close);
  }
}
export function closeAnimated() {
  const s = document.getElementById('surface')!;
  if (s.dataset.closing) return;
  s.dataset.closing = 'yes';
  const duration = matchMedia('(prefers-reduced-motion: reduce)').matches
    ? 0
    : parseFloat(getComputedStyle(s).getPropertyValue('--motion')) * 130;
  if (duration > 0) {
    const anim = s.animate([{ opacity: 1 }, { opacity: 0, transform: 'translateY(-3px) scale(.99)' }], {
      duration,
      fill: 'forwards',
    });
    void anim.finished.then(() => change('compact'));
  } else void change('compact');
}
