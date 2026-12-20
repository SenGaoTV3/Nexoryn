import {getCurrentWindow} from '@tauri-apps/api/window';
import { $, change, showError, type Snapshot } from '../shared/state';
import { icon, mark } from '../shared/icons';
import {miniPlayer} from '../media';
import './style.css';
import {initStrip,renderStrip} from './strip';
import {shellButtons,trayButtons} from '../taskbar';
import {monitor} from '../system_monitor';
import {weather} from '../weather';
import {clock} from '../clock';
import {runningApps,renderRunningApps} from '../running_apps';

export const hub = `
  <section id="compact">
    <button class="brand" id="brandSettings" title="Nexoryn · Cài đặt" aria-label="Cài đặt Nexoryn">${mark}</button>
    ${shellButtons}
    <button id="search" aria-label="Tìm ứng dụng">${icon('Search')}<span>Tìm</span></button>
    ${runningApps}
    <div id="barSpacer" aria-hidden="true"></div>
    ${monitor}
    ${miniPlayer}
    ${weather}
    ${clock}
    <span class="divider"></span>
    <div class="tools">
    ${trayButtons}
    <button class="tool" id="openMixer" title="Bộ trộn âm lượng" aria-label="Bộ trộn âm lượng">${icon('Volume2')}</button>
    <button class="tool" id="click" aria-label="Bấm xuyên"></button>
    <button class="tool" id="pin"></button>
    <button class="tool" id="open" title="Cài đặt" aria-label="Cài đặt">${icon('Settings2')}</button>
    <button class="tool" id="hide" title="Ẩn vào khay hệ thống" aria-label="Ẩn hub">${icon('Minus')}</button>
    </div>
  </section>`;

export function initHub() {
  // Keep labels visible for the whole hover, including over child images.
  $('compact').addEventListener('pointerover',e=>{
    const button=(e.target as Element).closest('#openWindows button,#trayPins button');
    if(button)$('barSpacer').dataset.hint=button.getAttribute('aria-label')||'';
  });
  if($('surface').classList.contains('topbar'))initStrip();
  $('click').onclick = () => change('toggleClick');
  $('pin').onclick = () => change('toggleTop');
  $('brandSettings').onclick = $('open').onclick = () => change('settings');
  $('search').onclick = () => change('launcher');
  $('openSpecs').onclick = () => change('specs');
  $('hide').onclick = () => change('hide');
  // Native dragging captures mouseup, so leave controls inside a drag region alone.
  document.addEventListener('mousedown', async event => {
    if (event.button !== 0 || event.defaultPrevented || !(event.target instanceof Element)) return;
    if (event.target.closest('#compact') || !event.target.closest('[data-drag]') ||
        event.target.closest('button, input, select, textarea, a, [contenteditable], [role="button"]')) return;
    try {
      await getCurrentWindow().startDragging();
      await change('remember');
    } catch(e) {showError(e)}
  });
}

export function renderHub(s:Snapshot) {
  const {config:c,registered,warning,launcherRegistered:sRegistered,visible}=s;
  renderRunningApps(visible&&c.services.runningApps&&s.performance!=='gaming',s.performance);
  for(const name of ['cpu','ram','network','weather','clock'] as const)$(name).hidden=!c.modules[name];
  $('search').hidden=!c.modules.launcher;
  $('search').classList.toggle('conflict',!sRegistered);
  const pin=$('pin');
  pin.title=c.alwaysOnTop?'Bỏ ghim trên cùng':'Luôn nổi trên cùng';
  pin.setAttribute('aria-label',pin.title);
  pin.setAttribute('aria-pressed',String(c.alwaysOnTop));
  pin.innerHTML=icon(c.alwaysOnTop?'Pin':'PinOff');
  const click=$('click');
  click.title = warning || (registered ? 'Bật / tắt bấm xuyên · '+c.shortcut : 'Phím tắt bị trùng. Vào Cài đặt để đổi.');
  click.setAttribute('aria-pressed',String(c.clickThrough));
  click.innerHTML = warning || !registered ? icon('CircleAlert') :
    c.clickThrough ? icon('MousePointerBan') : icon('MousePointer2');
  renderStrip(s);
}
