import type {Desktop} from '../theme/types';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {getCurrentWindow} from '@tauri-apps/api/window';

export interface Appearance {
  font: string;
  fontSize: number;
  opacity: number;
}
export interface Modules {
  cpu:boolean; ram:boolean; network:boolean; clock:boolean; weather:boolean;
  media:boolean; mixer:boolean; mediaMode:'icon'|'mini'|'lyrics'; lyricsOffset:number;
  islandMode:'auto'|'playing'|'always';
  launcher:boolean; city:string; launcherShortcut:string;
}
export interface TrayIcon {name:string; image:string}
export type DockId='spotify'|'discord'|'youtube'|'facebook';
export type Service='youtube'|'video'|'discord'|'stream'|'facebook'|'messenger';
export interface Options{
  dock:boolean; dockAutoHide:boolean; runningApps:boolean; pins:DockId[]; youtubeWidth:number; spectrum:boolean;
  mic:string; deafen:string; messengerFirst:boolean; notifications:boolean;
}
export interface Snapshot {
  config: {
    desktop:Desktop;
    appearance: Appearance;
    modules:Modules;
    services:Options;
    taskbar:{hidden:boolean; pins:TrayIcon[]};
    clickThrough: boolean;
    alwaysOnTop: boolean;
    shortcut: string;
  };
  performance:string;open:string[];
  registered: boolean;
  service:Service|null;
  settings_page:string|null;
  view: 'control'|'service'|'overflow'|'player'|'mixer'|'compact'|'settings'|'calendar'|'forecast'|'specs'|'launcher';
  launcherRegistered:boolean;
  visible:boolean;
  taskbar_active:boolean;
  warning: string;
}

type Action = 'toggleVisible'|'display'|'desktopShortcut'|'widgetLock'|'moveWidget'|'control'|'desktop'|'settingsPage'|'service'|'discordKey'|'serviceOptions'|'dockPins'|'setTaskbar'|'restoreTaskbar'|'overflow'|'pinTray'|'player'|'showPlayer'|'mixer'|'mediaMode'|'islandMode'|'lyricsOffset'|'refreshCatalog'|'toggleModule'|'city'|'launcherShortcut'|'calendar'|'forecast'|'specs'|'launcher'|'toggleClick' | 'toggleTop' | 'settings' | 'compact' | 'hide' | 'remember' | 'center' | 'appearance' | 'shortcut' | 'quit';
export const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
export function change(type: Action, value?: number[] | Desktop | Options | DockId[] | boolean | TrayIcon | Appearance | string | number) {
  return invoke<Snapshot>('change', {action: {type, value}}).catch(showError);
}
export function showError(err: unknown) {
  $('notice').textContent = String(err);
  $('surface').classList.add('error');
}
export async function watch(render: (state:Snapshot) => void) {
  await listen<Snapshot>('hub-state', event => render(event.payload),{target:getCurrentWindow().label});
  render(await invoke<Snapshot>('snapshot'));
}
export function setText(id:string,value:string){
  const el=$(id);
  if(el.textContent!==value)el.textContent=value;
}
