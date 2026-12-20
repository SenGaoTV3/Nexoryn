import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { $, setText, change, type Snapshot } from '../shared/state';
import { icon } from '../shared/icons';
import { Notices, islandState } from './state';
import './style.css';
const queue = new Notices();
let timer = 0,
  playing = false,
  hasSong = false,
  track = '',
  power = '',
  low = false,
  peak = 0;
let state: Snapshot | undefined;
let pinned = false;
let lastShape = '',
  foldTimer = 0,
  clipTimer = 0;
function reveal(wait = 2100) {
  const el = $('island');
  clearTimeout(foldTimer);
  clearTimeout(clipTimer);
  el.removeAttribute('data-folded');
  shape();
  if (pinned) return;
  foldTimer = window.setTimeout(() => {
    if (
      el.matches(':hover') ||
      el.querySelector(':focus-visible') ||
      queue.current ||
      state?.config.desktop.theme.preset === 'classic'
    )
      return;
    el.setAttribute('data-folded', '');
    clipTimer = window.setTimeout(shape, 220);
  }, wait);
}
const spectrum = '<span class="bars" aria-hidden="true">' + '<i></i>'.repeat(9) + '</span>';
export const islandExtra =
  '<button id="islandIdle" aria-label="Mở Media">' +
  icon('AudioLines') +
  '<span>Nexoryn</span></button><div id="alertBar" role="status"></div>';
export function notify(key: string, label: string, priority = 1) {
  if (state?.config.desktop.theme.preset === 'classic' || !state?.visible || state.performance === 'gaming')
    return;
  if (queue.push({ key, label, priority })) show();
}
function show() {
  clearTimeout(timer);
  sync();
  if (queue.current) reveal();
  else reveal(1200);
  if (queue.current)
    timer = window.setTimeout(() => {
      queue.next();
      show();
    }, 2150);
}
function sync() {
  if (!state) return;
  const mode = islandState(
    !!queue.current,
    state.config.modules.media,
    hasSong,
    state.config.modules.mediaMode === 'icon',
  );
  $('island').dataset.mode = mode;
  if (queue.current) setText('alertBar', queue.current.label);
  const { islandMode, media } = state.config.modules;
  const hold = media && (islandMode === 'always' || (islandMode === 'playing' && playing));
  if (hold !== pinned) {
    pinned = hold;
    reveal(600);
  } else shape();
}
export function songChange(id: string, title: string, isPlaying: boolean) {
  if (track && id && track !== id) notify('song', title);
  const changed = id !== track;
  track = id;
  hasSong = !!id;
  playing = isPlaying;
  if (!playing) draw(0);
  sync();
  if (state && changed) reveal();
}
export function powerChange(ac: boolean, battery: number | null) {
  const key = ac ? 'AC' : 'DC';
  if (power && key !== power) notify('power', ac ? 'Đã kết nối nguồn điện' : 'Đang dùng pin', 2);
  if (!ac && battery != null && battery <= 15 && !low) notify('low', 'Pin yếu · ' + battery + '%', 3);
  low = !ac && battery != null && battery <= 15;
  power = key;
}
export function draw(n: number) {
  peak = Math.min(1, Math.max(0, n / 100));
  for (const b of document.querySelectorAll<HTMLElement>('.bars i')) {
    b.style.transform = 'scaleY(' + ((Number(b.dataset.value) || 0) * 0.35 + peak * 0.65 + 0.08) + ')';
    b.dataset.value = String(peak);
    peak = Number(b.dataset.last) || 0;
    b.dataset.last = b.dataset.value;
  }
}
export function shape() {
  if (!state) return;
  const t = state.config.desktop.theme;
  const rects: number[][] = [];
  if (t.preset !== 'classic') {
    const add = (el: HTMLElement, r: number) => {
      const b = el.getBoundingClientRect();
      if (b.width && b.height) rects.push([b.x, b.y, b.width, b.height, Math.min(b.height, 2 * r)]);
    };
    add($('compact'), 0);
    const el = $('island'),
      b = el.getBoundingClientRect();
    if (b.width && b.height) {
      if (el.hasAttribute('data-folded')) rects.push([b.x + b.width / 2 - 48, b.y, 96, 10, -18]);
      else rects.push([b.x, b.y, b.width, b.height, -Math.min(44, 2 * t.radius)]);
    }
  }
  const key = JSON.stringify([rects, devicePixelRatio]);
  if (lastShape === key) return;
  lastShape = key;
  void invoke('clip_surface', { rects, through: false }).catch(() => {
    lastShape = '';
  });
}
export function initIsland() {
  $('fold').insertAdjacentHTML('beforebegin', spectrum);
  $('islandIdle').onclick = () => change('player');
  const tab = $('island');
  tab.onpointerenter = () => reveal();
  tab.onpointerleave = () => reveal(600);
  tab.addEventListener('focusin', () => reveal());
  tab.addEventListener('focusout', () => reveal(600));
  $('compact').addEventListener('pointermove', (e) => {
    if (
      tab.hasAttribute('data-folded') &&
      Math.abs(e.clientX - innerWidth / 2) < 54 &&
      e.clientY >= $('compact').offsetHeight - 12
    )
      reveal(900);
  });
  const size = new ResizeObserver(shape);
  size.observe($('compact'));
  size.observe($('island'));
  window.addEventListener('resize', shape);
  void listen<[number, boolean]>('level', (e) =>
    notify('volume', e.payload[1] ? 'Đã tắt tiếng' : 'Âm lượng   ' + e.payload[0] + '%', 2),
  );
  void listen<number>('audio-peak', (e) => {
    if (
      playing &&
      state?.visible &&
      state.performance === 'balanced' &&
      $('island').dataset.mode === 'compact'
    )
      draw(e.payload);
  });
}
export function renderIsland(s: Snapshot) {
  const initial =
    !state || !state.visible || state.config.desktop.theme.preset !== s.config.desktop.theme.preset;
  state = s;
  sync();
  if (initial) reveal();
}
