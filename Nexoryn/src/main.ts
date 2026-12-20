import './style.css';
import { invoke } from '@tauri-apps/api/core';
import { applyTheme } from './modules/theme';
import { overflow, initTaskbar, renderTaskbar } from './modules/taskbar';
import { player, initMedia, renderMedia } from './modules/media';
import { mixer, initMixer, renderMixer } from './modules/audio';
import { hub, initHub, renderHub } from './modules/hub';
import { settings, initSettings, renderSettings } from './modules/settings';
import { initMonitor } from './modules/system_monitor';
import { specs, initSpecs } from './modules/system_info';
import { calendar, initClock, renderClock } from './modules/clock';
import { forecast, renderWeather } from './modules/weather';
import { launcher, initLauncher, renderLauncher } from './modules/launcher';
import { $, watch, change, showError } from './modules/shared/state';

import { getCurrentWindow } from '@tauri-apps/api/window';
import { initDock } from './modules/dock';
import { services, initServices, renderServices } from './modules/services';
import './modules/theme/style.css';

import { initCenter, center, renderCenter } from './modules/control';
import { windowTools, closeAnimated } from './modules/theme/chrome';
import { initDesktop } from './modules/desktop';
import { initLevel } from './modules/control/level';
const label = getCurrentWindow().label;
if (label === 'desktop') {
  void initDesktop().catch(console.error);
} else if (label === 'dock' || label === 'windows-dock') {
  initDock().catch(console.error);
} else {
  const bar = label === 'hub',
    control = label === 'control';
  const service = ['discord', 'youtube', 'facebook'].includes(label);
  const surface = $('surface');
  surface.classList.toggle('topbar', bar);
  surface.innerHTML =
    services +
    hub +
    settings +
    calendar +
    forecast +
    launcher +
    (control ? center + player : player) +
    mixer +
    overflow +
    specs;
  $('compact').hidden = !bar;
  initHub();
  if (control) initCenter();
  if (bar || control || label === 'settings' || label === 'overflow') initTaskbar();
  if (service || label === 'settings') initServices().catch(showError);
  if (bar || control || label === 'player') initMedia();
  if (label === 'player') initLevel();
  if (bar || label === 'mixer') initMixer();
  if (label === 'settings') initSettings();
  if (bar || label === 'calendar') initClock();
  if (bar || control) initMonitor().catch(showError);
  if (label === 'specs') initSpecs();
  if (label === 'launcher') initLauncher().catch(showError);
  if (!bar) {
    windowTools(service ? 'service' : label);
    document.addEventListener(
      'click',
      (e) => {
        const target = (e.target as Element).closest('button');
        if (target?.id.startsWith('close') && target.id !== 'closeSearch' && target.id !== 'closeService') {
          e.stopImmediatePropagation();
          closeAnimated();
        }
      },
      true,
    );
  }
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && !e.isComposing && !bar) closeAnimated();
  });
  watch((s) => {
    surface.classList.toggle('error', !!s.warning || !s.registered);
    for (const view of [
      'compact',
      'settings',
      'launcher',
      'calendar',
      'forecast',
      control ? 'control' : 'player',
      'mixer',
      'overflow',
      'service',
      'specs',
    ])
      $(view).hidden = s.view !== view;
    applyTheme(s.config, s.performance);
    const a = s.config.appearance;
    const style = document.documentElement.style;
    style.setProperty('--opacity', String(a.opacity / 100));
    style.setProperty('--font', a.font);
    style.setProperty('--size', a.fontSize + 'px');
    if (control) renderCenter(s);
    if (bar) {
      renderHub(s);
      $('search').title = 'Tìm ứng dụng · ' + s.config.modules.launcherShortcut;
    }
    if (bar || label === 'forecast') renderWeather(s);
    if (label === 'settings') renderSettings(s);
    if (service || label === 'settings') renderServices(s);
    if (bar || control || label === 'settings' || label === 'overflow') renderTaskbar(s);
    if (bar || label === 'calendar') renderClock(s);
    if (label === 'launcher') renderLauncher(s);
    if (bar || label === 'player') renderMedia(s);
    if (bar || label === 'mixer') renderMixer(s);
  })
    .then(() => {
      if (!bar) void invoke('panel_ready');
    })
    .catch(showError);
}
