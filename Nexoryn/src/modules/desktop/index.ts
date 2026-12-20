import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { icon } from '../shared/icons';
import { change, watch, $, setText, type Snapshot } from '../shared/state';
import { dayInfo } from '../clock/vietnam';
import { applyTheme } from '../theme';
import { draw } from '../island';
import { alignment, snap } from './snap';
import { History } from './history';
import { initMedia, player, miniPlayer, renderMedia } from '../media';
import './style.css';

interface Sample {
  suspended?: boolean;
  cpu?: number;
  ram?: { used: string; total: string; available: string; percent: number };
  gpu?: { name: string; used: number | null; total: number; load: number | null };
  up?: string;
  down?: string;
  minutes?: number;
  disk?: number;
  power?: { battery: number | null };
}
const stats = ['cpu', 'ram', 'gpu'] as const;
const history = stats.map(() => new History());
let current: Snapshot,
  screenKey = '',
  timer = 0,
  thermal = 0,
  hover = '',
  last: Sample = {},
  handle = 0,
  coordinates = '',
  drag = false;
const row = (id: string, i: number) =>
  '<div class="plot" id="plot' +
  id +
  '">' +
  icon((['Cpu', 'MemoryStick', 'Monitor'] as const)[i]) +
  '<b>' +
  id.toUpperCase() +
  '</b><canvas width="200" height="56"></canvas><strong id="v' +
  id +
  '">N/A</strong></div>';
function clock() {
  clearTimeout(timer);
  if ($('wallClock').hidden) return;
  const d = new Date(),
    p = current.config.desktop;
  const pad = (value: number) => String(value).padStart(2, '0');
  setText('wallHour', pad(p.hour12 ? d.getHours() % 12 || 12 : d.getHours()));
  setText('wallMinute', pad(d.getMinutes()) + (p.seconds ? ':' + pad(d.getSeconds()) : ''));
  setText('ampm', p.hour12 ? (d.getHours() < 12 ? 'AM' : 'PM') : '');
  const date = d.toLocaleDateString('vi-VN', { weekday: 'long', day: 'numeric', month: 'long' });
  const info = dayInfo(d);
  setText('wallDate', date.charAt(0).toUpperCase() + date.slice(1));
  setText(
    'wallDetail',
    [p.lunar ? 'Âm lịch ' + info.moon : '', p.holidays ? info.holiday : ''].filter(Boolean).join(' · '),
  );
  const period = p.seconds ? 1000 : 60000;
  timer = window.setTimeout(clock, period - (Date.now() % period) + 15);
}
function chart(i: number, n: number) {
  const el = $('plot' + stats[i]).querySelector('canvas')!;
  const g = el.getContext('2d')!;
  g.clearRect(0, 0, 200, 56);
  if (!Number.isFinite(n)) return;
  const h = history[i];
  h.add(n);
  const values = h.values();
  const color = current.config.desktop.theme.accent;
  const gradient = g.createLinearGradient(0, 0, 0, 56);
  gradient.addColorStop(0, color + '80');
  gradient.addColorStop(1, color + '00');
  g.strokeStyle = color;
  g.lineWidth = 2.5;
  g.lineJoin = 'round';
  g.beginPath();
  for (const [j, v] of values.entries()) {
    const x = (j * 200) / Math.max(1, values.length - 1),
      y = 52 - v * 0.47;
    if (j === 0) g.moveTo(x, y);
    else g.lineTo(x, y);
    if (values.length === 1) g.lineTo(200, y);
  }
  g.stroke();
  g.lineTo(200, 56);
  g.lineTo(0, 56);
  g.fillStyle = gradient;
  g.fill();
}
function details() {
  const s = last;
  if (hover === 'ram')
    setText(
      'plotHint',
      s.ram
        ? 'Đã dùng ' + s.ram.used + ' / ' + s.ram.total + ' GB · Trống ' + s.ram.available + ' GB'
        : 'N/A',
    );
  if (hover === 'gpu')
    setText(
      'plotHint',
      s.gpu ? s.gpu.name + ' · VRAM ' + (s.gpu.used ?? 'N/A') + ' / ' + s.gpu.total + ' MiB' : 'N/A',
    );
}
async function heat() {
  clearTimeout(thermal);
  const r = await invoke<{ cpu: boolean; celsius: number; source: string } | null>('read_temperature').catch(
    () => null,
  );
  if (hover !== 'cpu') return;
  setText(
    'plotHint',
    r
      ? (r.cpu ? 'CPU · ' : 'Vùng nhiệt Windows · ') + r.source + '   ' + r.celsius.toFixed(1) + ' °C'
      : 'Cảm biến · N/A',
  );
  thermal = window.setTimeout(heat, 2500);
}
function update(s: Sample) {
  if (!current || !s || $('wallMonitor').hidden) return;
  const p = current.config.desktop;
  if (s.suspended) return;
  last = s;
  const values = [s.cpu, s.ram?.percent, s.gpu?.load];
  stats.forEach((k, i) => {
    if ($('plot' + k).hidden) return;
    const n = values[i] ?? NaN;
    setText('v' + k, Number.isFinite(n) ? n + '%' : 'N/A');
    chart(i, n);
  });
  if (p.traffic || p.theme.layout.includes('desktop:network'))
    setText('wallNet', '↓ ' + (s.down ?? '—') + '     ↑ ' + (s.up ?? '—'));
  setText(
    'wallExtra',
    [
      p.storage ? 'Ổ D  ' + (s.disk == null ? 'N/A' : s.disk + '%') : '',
      p.battery ? 'Pin  ' + (s.power?.battery == null ? 'N/A' : s.power.battery + '%') : '',
      p.uptime && s.minutes != null ? Math.floor(s.minutes / 60) + ' giờ ' + (s.minutes % 60) + ' phút' : '',
    ]
      .filter(Boolean)
      .join('   ·   '),
  );
  details();
}
const base = ['wallClock', 'wallMonitor', 'wallMedia'];
let ids = base,
  shortcutKey = '';
const itemKey = (id: string) =>
  screenKey + ($(id).dataset.shortcut ? 'shortcut/' + $(id).dataset.shortcut : id);
let resize: ResizeObserver;
function links(names: string[]) {
  const key = JSON.stringify(names);
  if (key === shortcutKey) return;
  shortcutKey = key;
  for (const id of ids.slice(base.length)) {
    resize.unobserve($(id));
    $(id).remove();
  }
  ids = base.slice();
  for (const [i, name] of names.entries()) {
    const el = document.createElement('button');
    el.id = 'desktopApp' + i;
    el.dataset.shortcut = name;
    el.className = 'widget desktopApp';
    el.title = name;
    el.innerHTML = icon('AppWindow') + '<span></span>';
    el.lastElementChild!.textContent = name;
    el.oncontextmenu = (e) => {
      e.preventDefault();
      if (!current.config.desktop.locked) void change('desktopShortcut', name);
    };
    el.onclick = async () => {
      if (!current.config.desktop.locked) return;
      try {
        await invoke('launch', { name });
      } catch (error) {
        el.title = String(error);
      }
    };
    $('surface').append(el);
    ids.push(el.id);
    resize.observe(el);
    draggable(el.id);
  }
  void loadIcons();
}
async function loadIcons() {
  for (const id of ids.slice(base.length)) {
    const el = $(id);
    if (!el) return;
    const name = el.dataset.shortcut;
    const src = await invoke<string | null>('shortcut_icon', { name }).catch(() => null);
    if (!src || !el.isConnected) continue;
    const img = new Image();
    img.src = src;
    img.alt = '';
    el.firstElementChild?.replaceWith(img);
  }
}
function clamp(x: number, limit: number) {
  return Math.max(0, Math.min(x, limit));
}
function place(el: HTMLElement, left: number, top: number, width: number) {
  el.style.left = left + 'px';
  el.style.top = top + 'px';
  if (el.dataset.shortcut) return;
  const side = alignment(left, width, innerWidth);
  if (el.dataset.align === side) return;
  el.dataset.align = side;
  if (el.id === 'wallMonitor') $('plotHint').dataset.align = side;
}
function position() {
  if (!current || drag) return;
  const p = current.config.desktop;
  for (const id of ids) {
    const el = $(id);
    if (el.hidden) continue;
    const rect = el.getBoundingClientRect();
    const w = innerWidth - rect.width,
      h = innerHeight - rect.height;
    const i = ids.indexOf(id) - base.length,
      cols = Math.max(1, Math.floor((innerWidth - 36) / (rect.width + 10)));
    const [x, y] =
      p.positions[itemKey(id)] ??
      (i < 0
        ? [id === 'wallClock' ? 40 : id === 'wallMonitor' ? w - 36 : w / 2, h - 36]
        : [24 + (i % cols) * (rect.width + 10), 24 + Math.floor(i / cols) * (rect.height + 12)]);
    place(el, clamp(x, w), clamp(y, h), rect.width);
  }
  hintPosition();
  clip();
}
function hintPosition() {
  const hint = $('plotHint');
  const monitor = $('wallMonitor');
  if (!hint.textContent || monitor.hidden) {
    delete monitor.dataset.detail;
    return;
  }
  const rect = monitor.getBoundingClientRect();
  hint.style.width = rect.width + 'px';
  hint.style.left = rect.left + 'px';
  const above = rect.top >= hint.offsetHeight;
  monitor.dataset.detail = hint.dataset.side = above ? 'above' : 'below';
  hint.style.top = (above ? rect.top - hint.offsetHeight : rect.bottom) + 'px';
}
function clip() {
  const visible = ids.filter((id) => !$(id).hidden);
  const meter = visible.includes('wallMonitor') ? visible.indexOf('wallMonitor') : null;
  const rects = visible.map((id) => {
    const r = $(id).getBoundingClientRect();
    return [r.x, r.y, r.width, r.height, id === 'wallClock' ? 0 : 36];
  });
  if (meter !== null && $('plotHint').textContent) {
    const r = $('plotHint').getBoundingClientRect();
    rects[meter][1] = Math.min(r.top, rects[meter][1]);
    rects[meter][3] += r.height;
  }
  for (const id of ['guideX', 'guideY']) {
    const el = $(id);
    if (el.hidden) continue;
    const r = el.getBoundingClientRect();
    rects.push([r.x, r.y, r.width, r.height, 0]);
  }
  const through =
    current.config.clickThrough || (current.config.desktop.through && current.config.desktop.locked);
  const key = JSON.stringify([screenKey, rects, through, meter, devicePixelRatio]);
  if (coordinates !== key) {
    coordinates = key;
    void invoke('clip_surface', { rects, through, meter }).catch(() => {
      coordinates = '';
    });
  }
}
function draggable(id: string) {
  const el = $(id);
  let x = 0,
    y = 0,
    peers: DOMRect[] = [];
  const finish = () => {
    drag = false;
    $('guideX').hidden = $('guideY').hidden = true;
    clip();
  };
  el.onpointerdown = (e) => {
    if (e.button !== 0 || current.config.desktop.locked) return;
    peers = ids.filter((k) => k !== id && !$(k).hidden).map((k) => $(k).getBoundingClientRect());
    e.preventDefault();
    el.setPointerCapture(e.pointerId);
    x = e.clientX - el.offsetLeft;
    y = e.clientY - el.offsetTop;
    drag = true;
  };
  el.onpointermove = (e) => {
    if (!drag || !el.hasPointerCapture(e.pointerId)) return;
    const step = current.config.desktop.grid || 1,
      r = el.getBoundingClientRect();
    const target = snap(
      { x: e.clientX - x, y: e.clientY - y, width: r.width, height: r.height },
      innerWidth,
      innerHeight,
      peers,
      step,
      e.altKey,
    );
    place(el, target.x.at, target.y.at, r.width);
    $('guideX').hidden = target.x.guide == null;
    $('guideX').style.left = (target.x.guide ?? 0) + 'px';
    $('guideY').hidden = target.y.guide == null;
    $('guideY').style.top = (target.y.guide ?? 0) + 'px';
    cancelAnimationFrame(handle);
    handle = requestAnimationFrame(clip);
  };
  el.onpointerup = () => {
    if (!drag) return;
    finish();
    const key = itemKey(id),
      xy: [number, number] = [el.offsetLeft, el.offsetTop];
    current.config.desktop.positions[key] = xy;
    void change('moveWidget', JSON.stringify([key, xy]));
  };
  el.onpointercancel = () => {
    finish();
    position();
  };
  el.onlostpointercapture = () => {
    if (drag) {
      finish();
      position();
    }
  };
}
async function monitor() {
  const data = await invoke<{ key: string }>('screen_info');
  screenKey = (data.key || 'primary') + '/';
  position();
}
export async function initDesktop() {
  const el = $('surface');
  el.className = 'desktop';
  el.innerHTML = `<button id="wallClock" class="widget" hidden><span><span id="wallHour"></span><b>:</b><span id="wallMinute"></span><em id="ampm"></em></span><span id="wallDate"></span><span id="wallDetail"></span></button>
 <section id="wallMonitor" class="widget" hidden>${stats.map(row).join('')}<div id="wallNet"></div><div id="wallExtra"></div></section><aside id="plotHint"></aside>
 <button id="wallMedia" class="widget" hidden><img id="songCover" alt=""><div><b id="songName"></b><span id="songArtist"></span><progress id="songTime" max="1" value="0"></progress><span id="songLine"></span></div><span class="bars" aria-hidden="true">${'<i></i>'.repeat(9)}</span></button>
 <div id="guideX" hidden></div><div id="guideY" hidden></div><div hidden>${miniPlayer}${player}</div>`;
  initMedia();
  await listen<number>('audio-peak', (e) => {
    if (!$('wallMedia').hidden) draw(e.payload);
  });
  for (const id of ids) draggable(id);
  $('wallClock').onclick = () => {
    if (current.config.desktop.locked) void change('calendar');
  };
  $('wallMedia').onclick = () => {
    if (current.config.desktop.locked) void change('player');
  };
  for (const k of stats) {
    const el = $('plot' + k);
    el.onpointerenter = () => {
      if (!current.config.desktop.locked) return;
      hover = k;
      if (k === 'cpu') {
        setText('plotHint', 'CPU · Đang đọc cảm biến…');
        void heat();
      } else details();
    };
    el.onpointerleave = () => {
      hover = '';
      clearTimeout(thermal);
      setText('plotHint', '');
    };
  }
  await listen('catalog-ready', () => void loadIcons());
  resize = new ResizeObserver(position);
  ids.forEach((id) => resize.observe($(id)));
  new MutationObserver(() => {
    hintPosition();
    clip();
  }).observe($('plotHint'), { childList: true, subtree: true, characterData: true });
  await monitor();
  window.addEventListener('resize', () => void monitor());
  await listen('tauri://move', () => void monitor());
  await listen<Sample>('monitor', (e) => update(e.payload));
  await watch((s) => {
    current = s;
    if (!s.config.desktop.locked || !s.visible) {
      hover = '';
      clearTimeout(thermal);
      setText('plotHint', '');
    }
    const d = s.config.desktop,
      m = s.config.modules,
      t = d.theme;
    applyTheme(s.config, s.performance);
    links(d.shortcuts);
    const graphs = d.meters && t.layout.includes('desktop:meters');
    $('wallClock').hidden = !(d.clock && m.clock && t.layout.includes('desktop:clock'));
    $('wallMonitor').hidden = !(
      (graphs && (m.cpu || m.ram || d.gpu)) ||
      d.traffic ||
      d.uptime ||
      d.storage ||
      d.battery ||
      t.layout.includes('desktop:network')
    );
    $('plotcpu').hidden = !graphs || !m.cpu;
    $('plotram').hidden = !graphs || !m.ram;
    $('plotgpu').hidden = !graphs || !d.gpu;
    if (
      hover &&
      ($('wallMonitor').hidden || $('plot' + hover).hidden || d.through || s.config.clickThrough)
    ) {
      hover = '';
      clearTimeout(thermal);
      setText('plotHint', '');
    }
    $('wallNet').hidden = !(d.traffic || t.layout.includes('desktop:network'));
    $('wallMedia').hidden = !m.media || !(d.song || t.layout.includes('desktop:media'));
    renderMedia({ ...s, visible: !$('wallMedia').hidden, view: 'player' });
    el.classList.toggle('edit', !d.locked);
    clock();
    position();
  });
  update(await invoke<Sample>('latest'));
}
