import {listen} from '@tauri-apps/api/event';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {invoke} from '@tauri-apps/api/core';
import {$,setText,change,type Snapshot,type Service} from '../shared/state';
import {icon} from '../shared/icons';
import {logo,nameOf} from '../dock';
import {controls,discordModes,initDiscord,renderDiscord} from '../discord';
import {youtubeModes} from '../youtube';
import {facebookModes} from '../facebook';
import {initServiceSettings,renderServiceSettings} from './settings';
import './style.css';

export const services=`
<section id="service" hidden>
  <div class="serviceHead" id="serviceHead">
    <div id="serviceBrand"></div>
    ${youtubeModes}${discordModes}${facebookModes}
    <span id="serviceStatus" role="status"></span>
    <button class="tool" id="webBack" title="Quay lại" aria-label="Quay lại">${icon('ArrowLeft')}</button>
    <button class="tool" id="webReload" title="Tải lại" aria-label="Tải lại">${icon('RefreshCw')}</button>
    <button class="tool" id="foldService" title="Thu về biểu tượng và đóng trang" aria-label="Thu về Dock">${icon('Minus')}</button>
    <button class="tool" id="closeService" title="Đóng" aria-label="Đóng dịch vụ">${icon('X')}</button>
  </div>
  ${controls}
  <div id="webPlaceholder">Đang mở dịch vụ…</div>
</section>`;
function configure(){
  document.querySelector<HTMLButtonElement>('[data-page="integrations"]')?.click();
  document.querySelector('.scroll')!.scrollTop=0;
}
// Wait for deliberate motion so a normal click still reaches the tab or button.
function initTitleDrag(){
  const head=$('serviceHead');
  let start:PointerEvent|null=null;
  let dragged=false;
  head.onpointerdown=e=>{
    if(e.button!==0||!e.isPrimary)return;
    dragged=false;
    start=e;
    (e.target as Element).setPointerCapture(e.pointerId);
  };
  head.onpointermove=e=>{
    if(!start||e.pointerId!==start.pointerId||!(e.buttons&1))return;
    if(Math.hypot(e.screenX-start.screenX,e.screenY-start.screenY)<4)return;
    start=null;
    dragged=true;
    void getCurrentWindow().startDragging().catch(err=>setText('serviceStatus',String(err)));
  };
  head.onpointerup=head.onpointercancel=()=>{start=null};
  head.addEventListener('click',e=>{
    if(dragged&&e.detail){e.preventDefault();e.stopPropagation()}
  },true);
}
export async function initServices(){
  initTitleDrag();
  initServiceSettings();initDiscord();
  for(const b of document.querySelectorAll<HTMLButtonElement>('[data-mode]')){
    b.onclick=()=>change('service',b.dataset.mode);
  }
  $('foldService').onclick=$('closeService').onclick=()=>change('compact');
  $('webReload').onclick=()=>invoke('web_navigation',{action:'reload'});
  $('webBack').onclick=()=>invoke('web_navigation',{action:'back'});
  $('configureVoice').onclick=()=>change('settingsPage','voice');
  const scope={target:getCurrentWindow().label};
  await listen<string>('service-status',e=>{
    setText('serviceStatus',e.payload);
    $('serviceStatus').title=e.payload;
  },scope);
  await listen<number>('service-unread',e=>{
    $('unread').hidden=!e.payload;
    setText('unread',String(e.payload));
  },scope);
  await listen('service-alert',()=>{setText('serviceStatus','Có thông báo mới')},scope);
}
let lastPage:string|null=null;
let last:Service|null=null;
export function renderServices(s:Snapshot){
  renderServiceSettings(s);
  if(s.view==='settings' && s.settings_page!==lastPage){
    lastPage=s.settings_page;
    if(lastPage)configure();
    if(lastPage==='voice')$('mic').focus();
  }
  const mode=s.service;
  if(mode!==last){
    $('unread').hidden=true;
    if(!(mode==='stream' && last==='discord' || mode==='discord' && last==='stream')){
      setText('serviceStatus','');
      $('serviceStatus').title='';
    }
    last=mode;
  }
  if(!mode)return;
  const id=mode==='stream'?'discord':mode==='video'?'youtube':mode==='messenger'?'facebook':mode;
  $('serviceBrand').innerHTML=logo(id)+'<strong>'+nameOf(id)+'</strong>';
  for(const group of ['youtube','discord','facebook'])$(group+'Modes').hidden=group!==id;
  for(const b of document.querySelectorAll<HTMLButtonElement>('[data-mode]')){
    b.setAttribute('aria-pressed',String(b.dataset.mode===mode));
  }
  $('discordControls').hidden=mode!=='discord';
  $('serviceStatus').style.visibility=mode==='discord'?'hidden':'';
  if(mode==='discord')renderDiscord(s);
  for(const el of ['webBack','webReload','webPlaceholder'])$(el).hidden=mode==='discord';
  if(s.warning && mode!=='discord')setText('serviceStatus',s.warning);
}
