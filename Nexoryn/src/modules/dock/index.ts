import { siSpotify, siDiscord, siYoutube, siFacebook } from 'simple-icons';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { applyTheme } from '../theme';
import { invoke } from '@tauri-apps/api/core';
import { receiveWindows, type Entry } from '../running_apps';
import { listen } from '@tauri-apps/api/event';
import { icon } from '../shared/icons';
import { $, change, type DockId, type Snapshot } from '../shared/state';
import './style.css';
import './glass.css';

const logos = { spotify: siSpotify, discord: siDiscord, youtube: siYoutube, facebook: siFacebook };
export const apps = Object.keys(logos) as DockId[];
export const nameOf = (id: DockId) => logos[id].title;
export const logo = (id: DockId) =>
  `<svg aria-hidden="true" viewBox="0 0 24 24" fill="#${id === 'discord' ? '8491ff' : id === 'facebook' ? '4d9bff' : logos[id].hex}"><path d="${logos[id].path}"/></svg>`;

async function launch(id: DockId, c: Snapshot['config']) {
  if (id === 'spotify') {
    if (!c.modules.media) await change('toggleModule', 'media');
    await change('player');
  } else await change('service', id === 'facebook' && c.services.messengerFirst ? 'messenger' : id);
}

export async function initDock() {
  const surface = $('surface');
  const label = getCurrentWindow().label,
    win = label === 'windows-dock';
  surface.classList.add('dock');
  function clip() {
    if (!current) return;
    const classic = current.desktop.theme.preset === 'classic';
    const d = current.desktop.splitDock ? -40 : 54;
    void invoke('clip_surface', {
      rects: classic ? [] : [[0, 0, innerWidth, innerHeight, d]],
      through: current.clickThrough,
    });
  }
  window.addEventListener('resize', clip);
  let current: Snapshot['config'],
    windows: Entry[] = [],
    opened: string[] = [],
    magnify = 1,
    profile = 'balanced',
    horizontal = false;
  function activity() {
    for (const b of surface.querySelectorAll<HTMLElement>('#rail button')) {
      const id = b.dataset.id!;
      b.classList.toggle(
        'live',
        opened.includes(id === 'spotify' ? 'player' : id) ||
          windows.some((v) => v.title.toLowerCase().includes(id)),
      );
    }
    const row = $('windowRail');
    if (!row) return;
    const buttons = new Map([...row.querySelectorAll('button')].map((b) => [b.dataset.win, b]));
    for (const item of windows) {
      let b = buttons.get(item.id);
      if (!b) {
        b = document.createElement('button');
        b.dataset.win = item.id;
        b.className = 'live';
        if (item.icon) {
          const img = document.createElement('img');
          img.src = item.icon;
          img.alt = '';
          b.append(img);
        } else b.innerHTML = icon('AppWindow');
        b.onclick = () => invoke('select_window', { id: item.id, minimize: b!.classList.contains('front') });
        b.oncontextmenu = (e) => {
          e.preventDefault();
          void openSettings();
        };
        row.append(b);
      }
      b.title = item.title;
      b.classList.toggle('front', item.active);
      buttons.delete(item.id);
      if (item.active) b.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }
    buttons.forEach((b) => b.remove());
  }
  let frame = 0;
  surface.onpointermove = (e) => {
    if (magnify === 1 || profile !== 'balanced' || e.buttons) return;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const buttons = Array.from(surface.querySelectorAll<HTMLElement>('button'));
      const scales = buttons.map((el) => {
        const r = el.getBoundingClientRect();
        const delta = horizontal ? e.clientX - r.x - r.width / 2 : e.clientY - r.y - r.height / 2;
        return 1 + (magnify - 1) * Math.exp((-delta * delta) / 2400);
      });
      buttons.forEach((b, i) => {
        const px = current.desktop.theme.icon * devicePixelRatio;
        const rounded = Math.round(scales[i] * px) / px;
        if (scales[i] < 1.01 || rounded === 1) b.style.removeProperty('--zoom');
        else b.style.setProperty('--zoom', 'scale(' + rounded + ')');
      });
    });
  };
  surface.onpointerleave = () => {
    cancelAnimationFrame(frame);
    surface.querySelectorAll('button').forEach((b) => b.style.removeProperty('--zoom'));
  };
  surface.addEventListener(
    'wheel',
    (e) => {
      if (horizontal) {
        e.preventDefault();
        const r = (e.target as Element).closest('div');
        if (r) r.scrollLeft += e.deltaY;
      }
    },
    { passive: false },
  );
  let key = '';
  function render(c: Snapshot['config']) {
    current = c;
    applyTheme(c, profile);
    const t = c.desktop.theme,
      modern = t.preset !== 'classic';
    const split = modern && c.desktop.splitDock;
    surface.classList.toggle('split', split);
    surface.classList.toggle('windows', win);
    horizontal = !split && modern && t.dockEdge === 'bottom';
    clip();
    surface.classList.toggle('bottom', horizontal);
    magnify = modern ? t.magnify / 100 : 1;
    const pins = win ? [] : c.services.pins;
    document.documentElement.style.setProperty('--opacity', String(c.appearance.opacity / 100));
    const next = [
      split,
      ...pins,
      c.services.messengerFirst,
      c.modules.media,
      modern,
      c.services.runningApps,
      c.desktop.customApps.join('|'),
    ].join('/');
    if (key === next) return;
    key = next;
    surface.innerHTML =
      '<div id="rail"></div><button id="dockSettings" aria-label="Cài đặt Dock" title="Cài đặt Dock">' +
      icon('Settings2') +
      '</button>';
    $('dockSettings').onclick = () => openSettings();
    const rail = $('rail');
    if (win) {
      $('dockSettings').innerHTML = icon('LayoutGrid');
      $('dockSettings').title = 'Start';
      $('dockSettings').setAttribute('aria-label', 'Start');
      $('dockSettings').onclick = () => invoke('open_shell', { target: 'start' });
    }
    if (modern && (win || !split)) {
      for (const name of c.desktop.customApps) {
        const b = document.createElement('button');
        b.textContent = name.slice(0, 2);
        b.title = name;
        void invoke<string | null>('shortcut_icon', { name }).then((src) => {
          if (src) {
            const img = new Image();
            img.src = src;
            img.alt = '';
            b.replaceChildren(img);
          }
        });
        b.className = 'customPin';
        b.onclick = () =>
          invoke('launch', { name }).catch(() => {
            b.title = 'Không có ứng dụng ' + name + ' trong Launcher';
          });
        b.oncontextmenu = (e) => {
          e.preventDefault();
          void change('desktop', {
            ...current.desktop,
            customApps: current.desktop.customApps.filter((x) => x !== name),
          });
        };
        surface.insertBefore(b, $('dockSettings'));
      }
      if (c.services.runningApps) {
        const row = document.createElement('div');
        row.id = 'windowRail';
        surface.insertBefore(row, $('dockSettings'));
      }
    }
    for (const id of pins) {
      const b = document.createElement('button');
      b.title = nameOf(id) + ' · Kéo để sắp xếp · Chuột phải để bỏ ghim';
      b.setAttribute('aria-label', nameOf(id));
      b.dataset.id = id;
      b.innerHTML = logo(id);
      rail.append(b);
      let start = 0,
        moved = false;
      b.onpointerdown = (e) => {
        if (e.button !== 0) return;
        start = horizontal ? e.clientX : e.clientY;
        moved = false;
        b.setPointerCapture(e.pointerId);
      };
      b.onpointermove = (e) => {
        if (
          !b.hasPointerCapture(e.pointerId) ||
          (Math.abs((horizontal ? e.clientX : e.clientY) - start) < 5 && !moved)
        )
          return;
        moved = true;
        b.classList.add('moving');
        // Use the entire destination slot, including its upper half. Moving
        // the node before measuring a slot can shift its neighbour by one.
        const items = [...rail.querySelectorAll('button')];
        const step = (horizontal ? rail.scrollWidth : rail.scrollHeight) / items.length;
        const y = horizontal
          ? e.clientX - rail.getBoundingClientRect().left + rail.scrollLeft
          : e.clientY - rail.getBoundingClientRect().top + rail.scrollTop;
        const index = Math.max(0, Math.min(items.length - 1, Math.floor(y / step)));
        const old = items.indexOf(b);
        if (index === old) return;
        rail.insertBefore(b, items[index + (old < index ? 1 : 0)] ?? null);
        b.setPointerCapture(e.pointerId);
      };
      b.onpointerup = (e) => {
        if (e.button !== 0 || !moved) return;
        b.classList.remove('moving');
        const order = [...rail.querySelectorAll('button')].map((x) => x.dataset.id as DockId);
        void change('dockPins', order);
      };
      b.onpointercancel = () => {
        key = '';
        render(c);
      };
      b.onclick = (e) => {
        if (!moved || !e.detail) void launch(id, c);
        moved = false;
      };
      b.oncontextmenu = (e) => {
        e.preventDefault();
        void change(
          'dockPins',
          pins.filter((p) => p !== id),
        );
      };
    }
    activity();
  }
  await receiveWindows(label, (items) => {
    windows = items;
    activity();
  });
  await listen<[string[], string]>('activity', (e) => {
    [opened, profile] = e.payload;
    activity();
  });
  await listen<Snapshot['config']>('dock-state', (e) => render(e.payload));
  const initial = await invoke<Snapshot>('snapshot');
  profile = initial.performance;
  opened = initial.open;
  render(initial.config);
}

export async function openSettings() {
  await change('settingsPage', 'integrations');
}
