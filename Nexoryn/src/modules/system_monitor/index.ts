import {listen} from '@tauri-apps/api/event';
import {invoke} from '@tauri-apps/api/core';
import {$,setText} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';
import {status} from '../hub/strip';

interface Sample {
  cpu?:number|null;
  ram?:{percent:number;used:string;available:string;total:string}|null;
  up?:string;
  down?:string;
}
export const monitor=`
 <div id="meters">
   <div id="cpu" class="meter" aria-describedby="cpuInfo">
     <span>CPU</span><div class="track"><div id="cpuFill"></div></div><strong id="cpuValue">—</strong>
     <div class="meterHint" id="cpuInfo" role="tooltip">
       <span id="thermalSource">Đang đọc cảm biến…</span><b id="thermalValue"></b>
     </div>
   </div>
   <div id="ram" class="meter" aria-describedby="ramInfo">
     <span>RAM</span><div class="track"><div id="ramFill"></div></div><strong id="ramValue">—</strong>
     <div class="meterHint" id="ramInfo" role="tooltip">
       <span>Đang dùng</span><b id="usedRam">—</b><span>Còn trống</span><b id="freeRam">—</b>
     </div>
   </div>
 </div>
 <div id="network">
   <div title="Tải xuống">${icon('ArrowDown')}<span id="down">—</span></div>
   <div title="Tải lên">${icon('ArrowUp')}<span id="up">—</span></div>
 </div>`;

function meter(id:string,value?:number|null){
  setText(id+'Value',value==null?'—':value+'%');
  const fill=$(id+'Fill');
  const width=(value??0)+'%';
  if(fill.style.width!==width)fill.style.width=width;
}
interface Reading{source:string;celsius:number;cpu:boolean}
function temperatureHover(){
  const cpu=$('cpu');
  let timer=0,generation=0;
  async function sample(token:number){
    const result=await invoke<Reading|null>('read_temperature').catch(()=>null);
    if(token!==generation||!cpu.matches(':hover'))return;
    setText('thermalSource',result
      ?(result.cpu?'CPU · ':'Vùng nhiệt Windows · ')+result.source
      :'Không đọc được cảm biến nhiệt độ');
    setText('thermalValue',result?result.celsius.toLocaleString('vi-VN',{maximumFractionDigits:1})+' °C':'');
    timer=window.setTimeout(()=>sample(token),2000);
  }
  cpu.onpointerenter=()=>{void sample(++generation)};
  cpu.onpointerleave=()=>{
    generation++;
    clearTimeout(timer);
  };
}
export async function initMonitor(){
  temperatureHover();
  const render=(s:Sample & Parameters<typeof status>[0])=>{
    if(!s)return;
    if($('batteryStatus'))status(s);
    if('cpu' in s)meter('cpu',s.cpu);
    if('ram' in s){
      meter('ram',s.ram?.percent);
      const gb=(value?:string)=>value?value.replace('.',',')+' GB':'—';
      setText('usedRam',gb(s.ram?.used));
      setText('freeRam',gb(s.ram?.available));
    }
    if('up' in s){
      setText('up',s.up??'—');
      setText('down',s.down??'—');
    }
  };
  await listen<Sample>('monitor',e=>render(e.payload));
  render(await invoke<Sample>('latest'));
}
