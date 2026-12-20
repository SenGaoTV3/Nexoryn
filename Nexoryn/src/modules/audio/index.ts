import {invoke} from '@tauri-apps/api/core';
import {$,change,setText,type Snapshot} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';

export const mixer=`<section id="mixer" hidden>
  <div class="panelHead" data-drag>${icon('Volume2')}Bộ trộn âm lượng
    <button class="tool" id="closeMixer" title="Đóng" aria-label="Đóng bộ trộn">${icon('X')}</button>
  </div>
  <div id="masterChannel"></div>
  <div id="channels"></div>
  <small id="audioStatus" role="status"></small>
</section>`;
interface Channel {id:string;name:string;volume:number;muted:boolean}
type Edit={id:string;volume?:number;muted?:boolean};
const pending=new Map<string,Edit>();
const rows=new Map<string,ReturnType<typeof buildRow>>();
let active=false,busy=false,timer=0;

function buildRow(channel:Channel){
  const row=document.createElement('div');
  row.className='channel';
  const master=channel.id.startsWith('master:');
  row.classList.toggle('master',master);
  const label=document.createElement('strong');
  label.textContent=channel.name;
  const mute=document.createElement('button');
  mute.className='tool';
  const range=document.createElement('input');
  range.type='range';
  range.min='0';range.max='100';range.step='1';
  range.setAttribute('aria-label',channel.name);
  const value=document.createElement('output');
  let muted:boolean|undefined,dragging=false;
  function paint(volume:number){
    range.value=String(volume);
    range.style.setProperty('--progress',volume+'%');
    value.textContent=volume+'%';
  }
  function drawMute(next:boolean){
    if(muted===next)return;
    muted=next;
    row.classList.toggle('muted',muted);
    mute.title=(muted?'Bật tiếng ':'Tắt tiếng ')+channel.name;
    mute.setAttribute('aria-label',mute.title);
    mute.innerHTML=icon(muted?'VolumeX':'Volume2');
  }
  function edit(change:Partial<Edit>){
    const id=channel.id;
    pending.set(id,{...pending.get(id),id,...change});
    clearTimeout(timer);
    timer=window.setTimeout(flush,25);
  }
  function update(){
    paint(+range.value);
    edit({volume:+range.value});
  }
  range.onpointerdown=()=>{dragging=true};
  range.onlostpointercapture=range.onpointerup=range.onpointercancel=()=>{dragging=false};
  range.oninput=update;
  row.onwheel=e=>{
    if(!e.deltaY)return;
    e.preventDefault();
    range.value=String(+range.value-Math.sign(e.deltaY)*2);
    update();
  };
  mute.onclick=()=>{drawMute(!muted);edit({muted})};
  row.append(label,mute,range,value);
  return {row,update(next:Channel){
    if(!dragging&&(range.value!==String(next.volume)||!value.textContent))paint(next.volume);
    drawMute(next.muted);
  }};
}
function render(list:Channel[]){
  const container=$('channels');
  const ids=new Set(list.map(c=>c.id));
  for(const [id,{row}] of rows){
    if(!ids.has(id)){row.remove();rows.delete(id)}
  }
  for(const c of list){
    let ui=rows.get(c.id);
    if(!ui){
      ui=buildRow(c);
      (c.id.startsWith('master:')?$('masterChannel'):container).append(ui.row);
      rows.set(c.id,ui);
    }
    if(!pending.has(c.id))ui.update(c);
  }
  setText('audioStatus',list.length===1?'Chưa có ứng dụng phát âm thanh.':'Kéo hoặc cuộn trên từng mục để chỉnh âm lượng.');
}
// Serialize writes and merge rapid wheel/slider updates per session.
async function flush(){
  if(busy||(!active&&!pending.size))return;
  busy=true;
  const edit=pending.values().next().value;
  if(edit)pending.delete(edit.id);
  try{
    const list=await invoke<Channel[]>('audio_channels',{edit:edit??null});
    if(active)render(list);
  }catch(e){
    if(active){
      if(!edit){clearRows()}
      setText('audioStatus',String(e)+' · Sẽ tự thử lại.');
    }
  }finally{
    busy=false;
    clearTimeout(timer);
    if(pending.size||active)timer=window.setTimeout(flush,pending.size?20:1500);
  }
}
function clearRows(){
  rows.clear();
  $('masterChannel').replaceChildren();
  $('channels').replaceChildren();
}
export function initMixer(){
  $('openMixer').onclick=()=>change('mixer');
  $('closeMixer').onclick=()=>change('compact');
}
export function renderMixer(s:Snapshot){
  $('openMixer').hidden=!s.config.modules.mixer;
  const next=s.config.modules.mixer&&s.visible&&s.view==='mixer';
  if(active===next)return;
  active=next;
  if(active){
    setText('audioStatus','Đang đọc thiết bị…');
    void flush();
  }else{
    if(!pending.size)clearTimeout(timer);
    clearRows();
  }
}
