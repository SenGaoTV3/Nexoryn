import {emitTo,listen} from '@tauri-apps/api/event';
import {invoke} from '@tauri-apps/api/core';
import {$} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';

export const runningApps=`<div id="running">
  <button id="openSpecs" aria-label="Thông tin máy tính" aria-haspopup="dialog">
    <img class="appDivider" src="app-divider.png" alt="" draggable="false">
  </button>
  <div id="openWindows" hidden role="group" aria-label="Ứng dụng đang mở"></div>
</div>`;
import {mergeWindows,type Delta} from "./delta";
export interface Entry{id:string;revision:string;title:string;active:boolean;icon:string|null}
const buttons=new Map<string,HTMLButtonElement>();
let enabled=false,version=0,timer=0;
function createButton(item:Entry){
  const b=document.createElement('button');
  if(item.icon){
    const img=document.createElement('img');
    img.src=item.icon;
    img.alt='';
    img.draggable=false;
    b.append(img);
  }else b.innerHTML=icon('AppWindow');
  b.onclick=async()=>{
    const minimize=b.classList.contains('current');
    try{await invoke('select_window',{id:item.id,minimize})}
    catch(err){b.title=String(err)}
    if(enabled)schedule(180);
  };
  return b;
}
let initial=false,interval=2400;
let cached:Entry[]=[];
function forward(target:string){
 void emitTo(target,'window-list',{changed:cached,removed:[],reset:true});
}
export async function receiveWindows(label:string,callback:(items:Entry[])=>void){
 let cache:Entry[]=[];
 await listen<Delta>('window-list',e=>{
    cache=mergeWindows(cache,e.payload);
    callback(cache);
 },{target:label});
 await emitTo('hub','window-request',label);
}
export function mirrorWindows(){void receiveWindows('control',reconcile)}
function reconcile(items:Entry[]){
  const list=$('openWindows');
  const live=new Set(items.map(t=>t.id));
  for(const [id,button] of buttons){
    if(!live.has(id)){button.remove();buttons.delete(id)}
  }
  // Keep the order stable while Windows changes its foreground Z-order.
  for(const item of items){
    let b=buttons.get(item.id);
    if(!b){b=createButton(item);buttons.set(item.id,b);list.append(b)}
    if(b.getAttribute('aria-label')!==item.title){
      b.setAttribute('aria-label',item.title);
      if(b.matches(':hover'))$('barSpacer').dataset.hint=item.title;
    }
    b.title=item.title;
    if(b.classList.contains('current')!==item.active){
      b.classList.toggle('current',item.active);
      if(item.active)b.scrollIntoView({block:'nearest',inline:'nearest'});
    }
  }
  list.hidden=!items.length;
}
function schedule(delay:number){
  clearTimeout(timer);
  const token=++version;
  timer=window.setTimeout(async()=>{
    try{
      const known=Object.fromEntries(cached.map(v=>[v.id,v.revision]));
      const delta=await invoke<Delta>('running_windows',{known});
      if(token===version){
        if(!delta.changed.length&&!delta.removed.length)return;
        cached=mergeWindows(cached,delta);
        reconcile(cached);
        for(const label of ['dock','windows-dock','control'])void emitTo(label,'window-list',delta);
      }
    }catch(e){console.warn('Không đọc được danh sách cửa sổ',e)}
    finally{if(token===version)schedule(interval)}
  },delay);
}
export function renderRunningApps(show:boolean,profile='balanced'){
  interval=profile==='balanced'?4800:9500;
  if(!initial){
    initial=true;
    void listen<string>('window-request',e=>{if(['dock','windows-dock','control'].includes(e.payload))forward(e.payload)},{target:'hub'});
    void listen('window-dirty',()=>{if(enabled)schedule(150)});
  }
  if(enabled===show)return;
  enabled=show;
  if(!enabled){version++;clearTimeout(timer);cached=[];reconcile([]);forward("dock");forward("control");return}
  $('openWindows').onwheel=e=>{
    const list=$('openWindows');
    if(list.scrollWidth>list.clientWidth){
      e.preventDefault();
      list.scrollLeft+=e.deltaY||e.deltaX;
    }
  };
  schedule(0);
}
