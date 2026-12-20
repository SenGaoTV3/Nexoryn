import {apps,nameOf,logo} from '../dock';
import {discordSettings} from '../discord';
import {youtubeSettings} from '../youtube';
import {facebookSettings} from '../facebook';
import {$,change,type Options,type Snapshot} from '../shared/state';
export const serviceSettings=`
<article id="integrations" hidden>
 <h1>Dock và dịch vụ</h1>
 <p>Kéo biểu tượng trên Dock để đổi thứ tự. Nhấp phải để bỏ ghim.</p>
 <div class="group">
   <div class="row">Hiện Dock bên trái<button class="switch" role="switch" aria-label="Hiện Dock bên trái" id="dock"></button></div>
   <div class="row">Tự ẩn Dock · Rê chuột sát mép trái để hiện<button class="switch" role="switch" aria-label="Tự ẩn Dock" id="dockAutoHide"></button></div>
   <div class="row">Ứng dụng đang mở trên thanh trên cùng<button class="switch" role="switch" aria-label="Hiện ứng dụng đang mở" id="runningApps"></button></div>
   <div class="pinApps">${apps.map(id=>`<button id="pin-${id}" aria-label="Ghim ${nameOf(id)}">${logo(id)}${nameOf(id)}</button>`).join('')}</div>
 </div>
 ${youtubeSettings}
 ${discordSettings}
 ${facebookSettings}
</article>`;
const toggles=['dock','dockAutoHide','runningApps','spectrum','messengerFirst','notifications'] as const;
let current:Options;
const field=(id:string)=>$<HTMLInputElement>(id);
export function initServiceSettings(){
  for(const id of toggles)$(id).onclick=()=>change('serviceOptions',{...current,[id]:!current[id]});
  $('youtubeWidth').onchange=()=>change('serviceOptions',{...current,youtubeWidth:+field('youtubeWidth').value});
  $('saveKeys').onclick=()=>change('serviceOptions',{...current,mic:field('mic').value.trim(),deafen:field('deafen').value.trim()});
  for(const id of apps)$('pin-'+id).onclick=()=>change('dockPins',current.pins.includes(id)?current.pins.filter(p=>p!==id):[...current.pins,id]);
}
export function renderServiceSettings(s:Snapshot){
  const o=s.config.services;
  for(const id of ['mic','deafen'] as const){
    if(!current||current[id]!==o[id]||s.view!=='settings')field(id).value=o[id];
  }
  current=o;
  for(const id of toggles)$(id).setAttribute('aria-checked',String(o[id]));
  for(const id of apps)$('pin-'+id).setAttribute('aria-pressed',String(o.pins.includes(id)));
  field('youtubeWidth').value=String(o.youtubeWidth);
}
