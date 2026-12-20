import {invoke} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {$,change,setText,type Snapshot} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';

export const launcher=`<section id="launcher" hidden>
  <div class="searchbox">${icon('Search')}
    <input id="query" type="text" aria-label="Tìm ứng dụng" placeholder="Tìm ứng dụng…" autocomplete="off" spellcheck="false" aria-controls="matches">
    <button class="tool" id="rescan" title="Quét lại ứng dụng" aria-label="Quét lại ứng dụng">${icon('RefreshCw')}</button>
    <button class="secondary" id="closeSearch" aria-label="Đóng tìm kiếm">Esc</button>
  </div>
  <div id="matches" role="listbox" aria-label="Ứng dụng"></div>
  <footer><span id="count" role="status"></span><span>↑ ↓ &nbsp; Chọn</span><span>${icon('CornerDownLeft')} Mở</span></footer>
</section>`;

type App={name:string; key:string};
const normalize=(s:string)=>s.toLowerCase().normalize('NFD').replace(/\p{M}/gu,'').replace(/đ/g,'d');
let apps:App[]=[],matches:App[]=[],index=0,active=false,opening=false;
const query=()=>$<HTMLInputElement>('query');

function select(i:number){
  if(!matches.length)return;
  const list=$('matches');
  list.children[index]?.setAttribute('aria-selected','false');
  index=(i+matches.length)%matches.length;
  const current=list.children[index];
  current.setAttribute('aria-selected','true');
  query().setAttribute('aria-activedescendant',current.id);
  current.scrollIntoView({block:'nearest'});
}
async function open(i:number){
  if(opening||!matches[i])return;
  opening=true;
  try{await invoke('launch',{name:matches[i].name})}
  catch(e){setText('count',String(e))}
  finally{opening=false}
}
function filter(){
  const q=normalize(query().value.trim());
  matches=apps.filter(app=>app.key.includes(q));
  if(q)matches.sort((a,b)=>a.key.indexOf(q)-b.key.indexOf(q));
  const rows=document.createDocumentFragment();
  for(const [i,app] of matches.entries()){
    const row=document.createElement('button');
    row.id='app-'+i;
    row.tabIndex=-1;
    row.setAttribute('role','option');
    row.setAttribute('aria-label',app.name);
    const badge=document.createElement('b');
    badge.textContent=app.name[0].toUpperCase();
    badge.style.setProperty('--hue',String(155+app.name.charCodeAt(0)*31%120));
    const name=document.createElement('span');
    name.textContent=app.name;
    row.append(badge,name);
    row.onclick=()=>open(i);
    row.title='Chuột phải để ghim hoặc gỡ trên desktop Nexoryn';
    row.oncontextmenu=async e=>{
      e.preventDefault();
      const state=await change('desktopShortcut',app.name);
      if(state)setText('count',state.warning||(state.config.desktop.shortcuts.includes(app.name)?'Đã ghim ':'Đã gỡ ')+app.name);
    };
    rows.append(row);
  }
  const list=$('matches');
  list.replaceChildren(rows);
  list.scrollTop=0;
  query().removeAttribute('aria-activedescendant');
  if(!matches.length)list.textContent=apps.length?'Không tìm thấy ứng dụng phù hợp':'Chưa có ứng dụng. Bấm quét lại để cập nhật.';
  setText('count',matches.length+' ứng dụng');
  select(0);
}
async function load(){
  const rows=await invoke<{name:string}[]>('catalog');
  apps=rows.map(row=>({...row,key:normalize(row.name)}));
  if(active)filter();
}
export async function initLauncher(){
  $('closeSearch').onclick=()=>change('compact');
  $('rescan').onclick=()=>{
    setText('count','Đang quét…');
    void change('refreshCatalog');
    query().focus();
  };
  query().oninput=filter;
  query().onkeydown=e=>{
    if(e.isComposing)return;
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();select(index+(e.key==='ArrowDown'?1:-1))}
    if(e.key==='Enter'&&!e.repeat)void open(index);
  };
  await listen('catalog-ready',load);
  await load();
}
export function renderLauncher(s:Snapshot){
  const now=s.view==='launcher'&&s.visible;
  $('search').title='Tìm ứng dụng · '+s.config.modules.launcherShortcut;
  if(active===now)return;
  active=now;
  query().value='';
  if(active){
    filter();
    query().focus();
    requestAnimationFrame(()=>query().focus());
  }else{
    $('matches').replaceChildren();
    matches=[];
  }
}
