import {invoke} from '@tauri-apps/api/core';
import {$,change,setText,type Snapshot,type TrayIcon} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';

const win='<svg viewBox="0 0 20 20" aria-hidden="true" fill="currentColor"><path d="M1 1h8v8H1zm10 0h8v8h-8zM1 11h8v8H1zm10 0h8v8h-8z"/></svg>';
export const shellButtons=`<div class="tools">
  <button class="tool" data-shell="start" aria-label="Start" title="Start">${win}</button>
  <button class="tool" data-shell="search" aria-label="Windows Search" title="Windows Search · Win + S">${icon('Search')}</button>
</div>`;
export const trayButtons=`
  <div class="tools" id="trayPins"></div>
  <button class="tool" id="openTray" title="Biểu tượng ẩn" aria-label="Biểu tượng ẩn">${icon('ChevronUp')}</button>
  <button class="tool" data-shell="notifications" title="Thông báo và lịch · Win + N" aria-label="Thông báo và lịch">${icon('Bell')}</button>
  <button class="tool" data-shell="quick" title="Cài đặt nhanh · Win + A" aria-label="Cài đặt nhanh">${icon('SlidersHorizontal')}</button>
  <span role="status" id="shellError" hidden></span>`;
export const overflow=`
<section id="overflow" hidden>
  <header data-drag><strong>Khay hệ thống</strong>
    <button id="reloadTray" class="tool" title="Đọc lại" aria-label="Đọc lại">${icon('RefreshCw')}</button>
    <button id="closeTray" class="tool" aria-label="Đóng khay" title="Đóng · Esc">${icon('X')}</button>
  </header>
  <div id="trayGrid"></div>
  <p id="trayStatus" role="status"></p>
</section>`;
export const taskbarSettings=`
<article id="taskbar" hidden>
  <h1>Taskbar và khay hệ thống</h1>
  <p>Giữ nguyên cài đặt tự ẩn của Windows.</p>
  <div class="group">
    <div class="row"><div><h3>Ẩn taskbar Windows</h3><small id="taskbarStatus"></small></div>
      <button class="switch" role="switch" id="hideTaskbar" aria-label="Ẩn taskbar Windows"></button>
    </div>
    <div class="row"><button class="secondary" id="restoreTaskbar">${icon('RefreshCw')}Khôi phục taskbar ngay</button></div>
  </div>
  <h3>Biểu tượng đã ghim</h3>
  <div id="pinList"></div>
  <p class="hint">Nếu cần khôi phục thủ công, chạy restore-taskbar.ps1 trong thư mục dự án.</p>
</article>`;

let pins:TrayIcon[]=[], entries:TrayIcon[]=[], active=false, busy=false;
let generation=0, toast=0, refreshTimer=0;
function error(e:unknown){
  if(active){setText('trayStatus',String(e));return}
  setText('shellError',String(e));
  $('shellError').hidden=false;
  clearTimeout(toast);
  toast=window.setTimeout(()=>$('shellError').hidden=true,4500);
}
async function activate(name:string,right:boolean){
  if(busy)return;
  busy=true;
  try{await invoke('tray_click',{name,right})}catch(e){error(e)}
  finally{busy=false}
}
function button(title:string,cls:string){
  const b=document.createElement('button');
  b.title=title;
  b.setAttribute('aria-label',title);
  b.className=cls;
  return b;
}
function trayButton(item:TrayIcon){
  const b=button(item.name,'tool trayIcon');
  const img=document.createElement('img');
  img.alt='';
  img.src=item.image;
  img.onerror=()=>b.hidden=true;
  b.append(img);
  b.onclick=()=>activate(item.name,false);
  b.oncontextmenu=e=>{e.preventDefault();void activate(item.name,true)};
  return b;
}
function pinButton(item:TrayIcon,pinned:boolean){
  const b=button((pinned?'Bỏ ghim ':'Ghim ')+item.name,'trayPin');
  b.innerHTML=icon(pinned?'PinOff':'Pin');
  b.onclick=()=>change('pinTray',item);
  return b;
}
function grid(){
  $('trayGrid').replaceChildren(...entries.map(item=>{
    const tile=document.createElement('div');
    const pinned=pins.some(p=>p.name===item.name);
    tile.className=pinned?'trayTile pinned':'trayTile';
    tile.append(trayButton(item),pinButton(item,pinned));
    return tile;
  }));
}
async function refresh(automatic=false){
  clearTimeout(refreshTimer);
  const id=++generation;
  if(!automatic)setText('trayStatus','Đang đọc khay Windows…');
  try{
    const result=await invoke<TrayIcon[]>('tray_icons');
    if(id!==generation)return;
    if(result.length!==entries.length||result.some((e,i)=>e.name!==entries[i].name||e.image!==entries[i].image)){
      entries=result;
      grid();
    }
    setText('trayStatus','Chuột phải để mở menu. Chọn dấu ghim để đưa biểu tượng lên thanh hub.');
  }catch(e){if(id===generation)error(e)}
  finally{
    if(active&&id===generation)refreshTimer=window.setTimeout(()=>refresh(true),10000);
  }
}
export function initTaskbar(){
  for(const b of document.querySelectorAll<HTMLButtonElement>('[data-shell]')){
    b.onclick=()=>invoke('open_shell',{target:b.dataset.shell}).catch(error);
  }
  $('openTray').onclick=()=>change('overflow');
  $('reloadTray').onclick=()=>refresh();
  $('closeTray').onclick=()=>change('compact');
  $('restoreTaskbar').onclick=()=>change('restoreTaskbar');
  $('hideTaskbar').onclick=()=>change('setTaskbar',$('hideTaskbar').getAttribute('aria-checked')!=='true');
  $('compact').addEventListener('wheel',e=>{
    if(e.defaultPrevented||e.deltaX||e.target instanceof HTMLInputElement)return;
    $('compact').scrollLeft+=e.deltaY;
  });
}
let pinKey='';
export function renderTaskbar(s:Snapshot){
  const t=s.config.taskbar;
  $('hideTaskbar').setAttribute('aria-checked',String(t.hidden));
  const status=!t.hidden?'Bật để tự ẩn mỗi lần mở Nexoryn.'
    :s.taskbar_active?'Tự ẩn khi mở Nexoryn, hiện lại khi ẩn hoặc thoát hub.'
    :!s.visible?'Sẽ ẩn khi hiện lại hub.':'Đã lưu lựa chọn nhưng chưa ẩn được taskbar.';
  setText('taskbarStatus',status);
  const key=JSON.stringify(t.pins);
  if(key!==pinKey){
    pins=t.pins;
    pinKey=key;
    $('trayPins').replaceChildren(...pins.filter(p=>/^data:image\/(png|bmp);base64,/.test(p.image)).map(item=>{
      const b=trayButton(item);
      b.removeAttribute('title');
      return b;
    }));
    $('pinList').replaceChildren(...pins.map(p=>{
      const row=document.createElement('div');
      const name=document.createElement('span');
      name.textContent=p.name;
      row.append(name,pinButton(p,true));
      return row;
    }));
    if(!pins.length)setText('pinList','Chưa ghim biểu tượng nào.');
    if(active)grid();
  }
  const show=s.view==='overflow'&&s.visible;
  if(active===show)return;
  active=show;
  if(active)void refresh();
  else{clearTimeout(refreshTimer);generation++;entries=[];grid()}
}
