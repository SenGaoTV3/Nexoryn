import { mirrorWindows } from '../running_apps';
import { invoke } from '@tauri-apps/api/core';
import { $, change, setText, type Snapshot } from '../shared/state';
import { icon } from '../shared/icons';
import { renderMedia } from '../media';
import { initLevel } from './level';
import './style.css';
type Item = [string, Parameters<typeof icon>[0], string];
const actions: Item[] = [
  ['shell:start', 'LayoutGrid', 'Start'],
  ['shell:search', 'Search', 'Search'],
  ['shell:notifications', 'Bell', 'Thông báo'],
  ['shell:quick', 'SlidersHorizontal', 'Cài đặt nhanh'],
  ['wifi', 'Wifi', 'Wi-Fi'],
  ['ethernet', 'EthernetPort', 'Ethernet'],
  ['bluetooth', 'Bluetooth', 'Bluetooth'],
  ['air', 'Plane', 'Máy bay'],
  ['brightness', 'Sun', 'Độ sáng'],
  ['audio', 'Headphones', 'Đầu ra'],
  ['mic', 'Mic', 'Mic'],
  ['silent', 'Bell', 'Tập trung'],
  ['night', 'Moon', 'Ánh sáng đêm'],
  ['energy', 'Zap', 'Nguồn điện'],
  ['battery', 'Battery', 'Pin'],
  ['settings', 'Settings2', 'Windows'],
  ['hub:calendar', 'CalendarDays', 'Lịch'],
  ['hub:forecast', 'CloudSun', 'Thời tiết'],
  ['hub:launcher', 'Search', 'Launcher'],
  ['hub:player', 'Music2', 'Media'],
  ['hub:mixer', 'Volume2', 'Bộ trộn'],
  ['hub:overflow', 'ChevronUp', 'Khay'],
  ['hub:specs', 'Monitor', 'Cấu hình máy'],
  ['shell:desktops', 'Layers', 'Task View'],
  ['hub:toggleTop', 'Pin', 'Luôn nổi'],
  ['hub:toggleClick', 'MousePointer2', 'Bấm xuyên'],
  ['hub:toggleVisible', 'Eye', 'Ẩn hub'],
  ['hub:settings', 'Settings2', 'Nexoryn'],
];
const power: Item[] = [
  ['lock', 'Lock', 'Khóa'],
  ['sleep', 'Moon', 'Ngủ'],
  ['restart', 'RefreshCw', 'Khởi động lại'],
  ['shutdown', 'Power', 'Tắt máy'],
];
const buttons = (items: Item[]) =>
  items
    .map(
      ([action, k, label]) =>
        '<button data-act="' + action + '">' + icon(k) + '<span>' + label + '</span></button>',
    )
    .join('');
export const center = `<section id="control" hidden>
<div class="panelHead" data-drag>${icon('SlidersHorizontal')}Trung tâm điều khiển<button class="tool" aria-label="Đóng" id="closeControl">${icon('X')}</button></div>
<div id="centerScroll">
<div id="quickMonitor"></div><div id="quickSong"></div>
<div id="centerApps"></div><div id="centerTray"></div>
<div class="actions">${buttons(actions)}</div>
<button class="secondary" id="editWidgets"></button><div class="actions energy">${buttons(power)}</div>
<div role="status" id="quickStatus"></div>
</div></section>`;
export function initCenter() {
  $('quickMonitor').after($('masterQuick'));
  $('quickSong').append($('mini'));
  $('editWidgets').onclick = () => change('widgetLock');
  initLevel();
  mirrorWindows();
  $('quickMonitor').append($('meters'), $('network'));
  $('centerApps').append($('running'));
  $('centerTray').append($('trayPins'));
  $('openSpecs').onclick = () => change('specs');
  $('closeControl').onclick = () => change('compact');
  for (const el of document.querySelectorAll<HTMLButtonElement>('[data-act]')) {
    el.onclick = async () => {
      const [action, target] = el.dataset.act!.split(':');
      try {
        if (action === 'hub') await change(target as Parameters<typeof change>[0]);
        else if (action === 'shell') await invoke('open_shell', { target });
        else if (el.closest('.energy')) await invoke('power_action', { action });
        else await invoke('system_page', { page: action });
      } catch (e) {
        setText('quickStatus', String(e));
      }
    };
  }
}
export function renderCenter(s: Snapshot) {
  const c = s.config;
  $('editWidgets').hidden = c.desktop.theme.preset === 'classic';
  setText('editWidgets', c.desktop.locked ? 'Sắp xếp desktop' : 'Xong · Khóa vị trí');
  renderMedia({ ...s, view: 'compact', config: { ...c, modules: { ...c.modules, mediaMode: 'mini' } } });
  for (const key of ['cpu', 'ram', 'network'] as const) $(key).hidden = !c.modules[key];
  $('openWindows').style.display = c.services.runningApps ? '' : 'none';
  const values: Record<string, boolean> = { toggleTop: c.alwaysOnTop, toggleClick: c.clickThrough };
  for (const b of document.querySelectorAll<HTMLButtonElement>('[data-act]')) {
    const id = b.dataset.act!.startsWith('hub:') ? b.dataset.act!.split(':')[1] : '';
    b.classList.toggle('activeTile', !!values[id] || s.open.includes(id));
    b.disabled =
      (id === 'launcher' && !c.modules.launcher) ||
      (id === 'forecast' && !c.modules.weather) ||
      (id === 'mixer' && !c.modules.mixer) ||
      (id === 'player' && !c.modules.media);
  }
  setText('quickStatus', s.warning || 'Chế độ · ' + s.performance);
}
