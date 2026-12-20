import {$,change,setText,type Snapshot} from '../shared/state';
import {icon} from '../shared/icons';
import {dayInfo} from './vietnam';
import './style.css';

export const clock=`<button id="clock" title="Mở lịch tháng" aria-label="Mở lịch tháng">
    <strong id="time"></strong><span id="date"></span>
</button>`;
export const calendar=`<section id="calendar" hidden>
  <div class="calHead" data-drag>
    <button class="tool" id="prevMonth" aria-label="Tháng trước">${icon('ChevronLeft')}</button>
    <b id="month"></b>
    <button class="tool" id="nextMonth" aria-label="Tháng sau">${icon('ChevronRight')}</button>
    <button class="tool" id="closeCal" aria-label="Đóng lịch">${icon('X')}</button>
  </div>
  <div class="weeks">${['T2','T3','T4','T5','T6','CN'].map(d=>'<span>'+d+'</span>').join('')}</div>
  <div class="weeks" id="days"></div>
  <div class="calFoot"><span>Âm lịch <span>· N là tháng nhuận</span></span>
    <button class="secondary" id="today">Hôm nay</button>
  </div>
</section>`;

let shown=new Date(),active=false,timer:number|undefined;
function draw(){
  const y=shown.getFullYear(),m=shown.getMonth(),today=new Date();
  const offset=(new Date(y,m,1).getDay()+6)%7;
  setText('month','Tháng '+(m+1)+' · '+y);
  const fragment=document.createDocumentFragment();
  for(let i=0;i<42;i++){
    const day=new Date(y,m,i+1-offset);
    const cell=document.createElement('div');
    const {moon,holiday}=dayInfo(day);
    const lunar=document.createElement('small'),solar=document.createElement('b'),event=document.createElement('span');
    lunar.textContent=moon;
    const outside=day.getMonth()!==m;
    solar.textContent=String(day.getDate())+(outside?'/'+(day.getMonth()+1):'');
    event.textContent=holiday;
    cell.append(lunar,solar,event);
    cell.title=[day.toLocaleDateString('vi-VN'),moon&&'Âm lịch '+moon.replace('N',' nhuận'),holiday].filter(Boolean).join(' · ');
    cell.classList.toggle('outside',outside);
    cell.classList.toggle('today',day.toDateString()===today.toDateString());
    fragment.append(cell);
  }
  $('days').replaceChildren(fragment);
}
function tick(){
  const d=new Date();
  const date=d.toLocaleDateString('vi-VN',{weekday:'long',day:'2-digit',month:'2-digit'});
  setText('time',d.toLocaleTimeString('vi-VN',{hour:'2-digit',minute:'2-digit',hourCycle:'h23'}));
  if($('date').textContent!==date){
    setText('date',date);
    if(active)draw();
  }
  timer=window.setTimeout(tick,60050-Date.now()%60000);
}
export function initClock(){
  $('clock').onclick=()=>change('calendar');
  $('closeCal').onclick=()=>change('compact');
  $('today').onclick=()=>{shown=new Date();draw()};
  for(const [id,delta] of [['prevMonth',-1],['nextMonth',1]] as const){
    $(id).onclick=()=>{shown=new Date(shown.getFullYear(),shown.getMonth()+delta,1);draw()};
  }
}
export function renderClock(s:Snapshot){
  if(!active && s.view==='calendar'){shown=new Date();draw()}
  active=s.view==='calendar';
  clearTimeout(timer);
  if(s.config.modules.clock && s.visible)tick();
}
