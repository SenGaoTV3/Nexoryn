import {invoke} from '@tauri-apps/api/core';
import {$,change,setText,type Snapshot} from '../shared/state';
import {emitTo,listen} from '@tauri-apps/api/event';
import {showReport,symbol,type Report} from './report';
export {forecast} from './report';
import {icon} from '../shared/icons';
import './style.css';

export const weather=`<button id="weather" aria-label="Xem dự báo thời tiết">
  <span id="sky"></span><div><strong id="temp"></strong><span id="place"></span></div>
</button>`;
let city='',timer:number|undefined,version=0,busy=false,details=false,initialized=false;
async function update(refresh=false){
  if(!city||busy)return;
  clearTimeout(timer);
  const token=++version;
  busy=true;
  let delay=15*60_000;
  try {
    $('refreshForecast').toggleAttribute('disabled',true);
    if(details)setText('forecastStatus','Đang cập nhật…');
    const report=await invoke<Report>('weather',{city,refresh});
    if(token!==version)return;
    if(details){
      showReport(report);
      if(refresh)void emitTo('hub','weather-updated',city);
      return;
    }
    const now=report.current;
    $('sky').innerHTML=icon(symbol(now.weather_code,now.is_day));
    setText('temp',Math.round(now.temperature_2m)+'°C');
    setText('place',report.city);
    $('weather').title=report.city+' · Xem dự báo thời tiết';
  }catch(error){
    if(token!==version)return;
    const unknown=String(error).includes('Không tìm thấy');
    setText('temp',unknown?'Không tìm thấy':'Chưa có dữ liệu');
    $('sky').innerHTML=icon('CloudOff');
    $('weather').title=unknown?'Kiểm tra tên địa điểm trong Cài đặt':'Không tải được thời tiết. Bấm để thử lại.';
    setText('forecastStatus',unknown?'Không tìm thấy địa điểm. Kiểm tra Cài đặt.':'Không thể cập nhật. Kiểm tra mạng và thử lại.');
    delay=unknown?15*60_000:120_000;
  }finally{
    if(token===version){
      busy=false;
      $('refreshForecast').removeAttribute('disabled');
      timer=window.setTimeout(update,delay);
    }
  }
}
export function renderWeather(s:Snapshot){
  if(!initialized){
    initialized=true;
    details=s.view==='forecast';
    $('weather').onclick=()=>change('forecast');
    $('refreshForecast').onclick=()=>update(true);
    $('closeForecast').onclick=()=>change('compact');
    if(!details)void listen<string>('weather-updated',e=>{if(e.payload===city)void update()});
  }
  const next=s.visible&&s.config.modules.weather?s.config.modules.city:'';
  if(city===next)return;
  city=next;version++;busy=false;
  clearTimeout(timer);
  if(!city)return;
  $('forecastData').hidden=true;
  setText('forecastPlace',city);
  $('sky').innerHTML=icon('Cloud');
  setText('temp','Đang tải…');setText('place',city);
  void update();
}
