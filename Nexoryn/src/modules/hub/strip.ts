import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { change, $, setText, type Snapshot } from '../shared/state';
import { icon } from '../shared/icons';
import { initIsland, islandExtra, powerChange, renderIsland } from '../island';
import './strip.css';
const btn = (id: string, key: Parameters<typeof icon>[0], name: string, extra = '') =>
  '<button id="' + id + '" aria-label="' + name + '" title="' + name + '">' + icon(key) + extra + '</button>';
const shell =
  '<div id="leftZone"></div><div id="centerZone"></div><div id="island">' +
  islandExtra +
  '</div><div id="rightZone"></div>' +
  btn('openCenter', 'SlidersHorizontal', 'Trung tâm điều khiển') +
  '<div id="parking" hidden></div>';
let frame = 0;
function fitLater() {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(fit);
}
let original: Element[] = [],
  modules: Record<string, HTMLElement> = {},
  last = '',
  current: Snapshot;
let desktops: [number, number] | null = null;
export function drawWorkspaces(data: [number, number] | null) {
  desktops = data;
  const el = $('workspace');
  const d = current?.config.desktop;
  el.replaceChildren();
  for (let i = 0; i < Math.min(data?.[0] || 1, d?.workspaces || 4); i++) {
    const button = document.createElement('button');
    const name = d?.names[i];
    button.textContent = data ? name || String(i + 1).padStart(2, '0') : 'Task View';
    button.title = data ? 'Chuyển desktop ' + (i + 1) : 'Mở Task View · Win + Tab';
    button.setAttribute('aria-pressed', String(data?.[1] === i));
    button.onclick = () => switchDesktop(data ? i : -1);
    el.append(button);
  }
  fitLater();
}
function switchDesktop(i: number) {
  void invoke('workspace', { index: i }).then(() => window.setTimeout(() => void loadDesktops(), 400));
}
async function loadDesktops() {
  drawWorkspaces(await invoke<[number, number] | null>('workspace'));
}
export function initStrip() {
  const bar = $('compact');
  original = Array.from(bar.children);
  bar.insertAdjacentHTML('beforeend', shell);
  $('parking').innerHTML =
    '<div id="workspace"></div>' +
    btn('linkStatus', 'Wifi', 'Kết nối mạng') +
    btn('batteryStatus', 'Battery', 'Nguồn và pin', '<span id="charge">N/A</span>') +
    '<div id="trayGroup"></div>';
  const logo = $('brandSettings');
  logo.insertAdjacentHTML('beforeend', '<b>Nexoryn</b><span class="divider"></span>');
  logo.oncontextmenu = (e) => {
    e.preventDefault();
    void change('settings');
  };
  $('openCenter').onclick = () => change('control');
  $('linkStatus').onclick = () => invoke('open_shell', { target: 'quick' });
  $('batteryStatus').onclick = () => invoke('system_page', { page: 'battery' });
  $('workspace').onwheel = (e) => {
    if (!desktops) return;
    e.preventDefault();
    const n = desktops[1] + Math.sign(e.deltaY);
    if (n >= 0 && n < desktops[0]) switchDesktop(n);
  };
  modules = {
    workspace: $('workspace'),
    search: $('search'),
    weather: $('weather'),
    link: $('linkStatus'),
    battery: $('batteryStatus'),
    volume: $('openMixer'),
    meters: $('meters'),
    network: $('network'),
    clock: $('clock'),
    media: $('mini'),
    running: $('running'),
    tray: $('trayGroup'),
    specs: $('openSpecs'),
  };
  void listen<[number, number] | null>('workspaces', (e) => drawWorkspaces(e.payload));
  void loadDesktops();
  initIsland();
  const observer = new ResizeObserver(fit);
  observer.observe(bar);
  observer.observe($('island'));
  observer.observe($('centerZone'));
  const changes = new MutationObserver(fitLater);
  changes.observe($('weather'), { childList: true, subtree: true });
  window.addEventListener('resize', fit);
}
function fit() {
  if (!current || current.config.desktop.theme.preset === 'classic') return;
  const span = $('island').offsetWidth / 2;
  const middle = $('centerZone');
  middle.style.left = 'calc(50% + ' + (span ? span + 12 : 0) + 'px)';
  middle.style.transform = span ? '' : 'translateX(-50%)';
  middle.style.maxWidth = Math.max(0, innerWidth / 2 - span - 140) + 'px';
  const reserve = span ? span + middle.offsetWidth + (middle.offsetWidth ? 12 : 0) : middle.offsetWidth / 2;
  $('compact').style.setProperty('--mid', reserve + 12 + 'px');
  $('compact').style.setProperty('--left-gap', (span || reserve) + 12 + 'px');
  for (const id of ['leftZone', 'rightZone']) {
    const group = $(id);
    const items = Array.from(group.children) as HTMLElement[];
    items.forEach((el) => el.classList.remove('overflowed'));
    for (const el of items
      .reverse()
      .sort(
        (a, b) =>
          Number(a.id === 'search') - Number(b.id === 'search') ||
          Number(a.id === 'brandSettings') - Number(b.id === 'brandSettings'),
      )) {
      const bounds = group.getBoundingClientRect();
      if (
        items.every((child) => {
          const r = child.getBoundingClientRect();
          return r.width === 0 || (r.left >= bounds.left - 1 && r.right <= bounds.right + 1);
        })
      )
        break;
      if (el.id !== 'brandSettings') el.classList.add('overflowed');
    }
  }
}
export function renderStrip(s: Snapshot) {
  current = s;
  const t = s.config.desktop.theme,
    classic = t.preset === 'classic';
  $('brandSettings').title = classic
    ? 'Nexoryn · Cài đặt'
    : 'Nexoryn · Trung tâm điều khiển · Chuột phải để cài đặt';
  $('brandSettings').onclick = () => change(classic ? 'settings' : 'control');
  const key = JSON.stringify([
    t,
    s.config.desktop.names,
    s.config.desktop.workspaces,
    s.config.modules,
    s.config.services.runningApps,
  ]);
  if (key !== last) {
    last = key;
    for (const item of Object.values(modules)) {
      $('parking').append(item);
      item.classList.remove('iconOnly', 'overflowed');
    }
    $('leftZone').replaceChildren();
    $('rightZone').replaceChildren();
    const tools = original.at(-1)!;
    const bar = $('compact');
    if (classic) {
      for (const item of original) bar.insertBefore(item, $('leftZone'));
      $('running').prepend($('openSpecs'));
      tools.prepend($('trayPins'), $('openTray'));
      tools.insertBefore($('openMixer'), $('click'));
    } else {
      for (const item of original) $('parking').append(item);
      $('leftZone').append($('brandSettings'));
      $('trayGroup').append($('trayPins'), $('openTray'));
      for (const slot of t.layout) {
        const [side, id] = slot.split(':'),
          el = modules[id];
        if (!el) continue;
        if (side === 'center') {
          if (id === 'media') $('island').prepend(el);
          else $('centerZone').append(el);
        }
        if (side === 'left' || side === 'right' || side === 'icon') {
          el.classList.toggle('iconOnly', side === 'icon');
          $(side === 'left' ? 'leftZone' : 'rightZone').append(el);
        }
      }
      if (!t.layout.includes('center:media')) $('island').classList.add('noCenter');
      else $('island').classList.remove('noCenter');
      drawWorkspaces(desktops);
    }
  }
  renderIsland(s);
  if (!classic) requestAnimationFrame(fit);
}
let previous = '';
export function status(data: {
  power?: { ac: boolean; battery: number | null; charging: boolean };
  connection?: string;
}) {
  if (!data) return;
  const p = data.power;
  if (p) {
    powerChange(p.ac, p.battery);
    setText('charge', p.battery == null ? (p.ac ? 'AC' : 'N/A') : p.battery + '%');
    $('batteryStatus').classList.toggle('charging', p.charging);
  }
  if (data.connection && previous !== data.connection) {
    previous = data.connection;
    $('linkStatus').innerHTML = icon(
      previous === 'wifi' ? 'Wifi' : previous === 'ethernet' ? 'EthernetPort' : 'WifiOff',
    );
    $('linkStatus').title =
      previous === 'wifi' ? 'Wi-Fi' : previous === 'ethernet' ? 'Ethernet' : 'Chưa xác định kết nối';
  }
}
