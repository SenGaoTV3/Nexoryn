import {$,setText} from '../shared/state';
import {icon} from '../shared/icons';

type Series<K extends string>={time:string[]}&Record<K,(number|null)[]>;
export interface Report {
  city:string;
  current:{time:string;temperature_2m:number;weather_code:number;is_day:number;
    relative_humidity_2m:number;apparent_temperature:number;surface_pressure:number;
    wind_speed_10m:number;wind_direction_10m:number;wind_gusts_10m:number;
    precipitation:number;cloud_cover:number;visibility:number;uv_index:number};
  hourly:Series<'temperature_2m'|'weather_code'|'is_day'|'precipitation_probability'>;
  daily:Series<'temperature_2m_min'|'temperature_2m_max'|'weather_code'|'precipitation_probability_max'|'uv_index_max'>
    &{sunrise:string[];sunset:string[]};
}

export const forecast=`<section id="forecast" hidden>
  <div class="forecastHead" data-drag>
    <strong id="forecastPlace"></strong>
    <button class="tool" id="refreshForecast" aria-label="Cập nhật thời tiết" title="Cập nhật">${icon('RefreshCw')}</button>
    <button class="tool" id="closeForecast" aria-label="Đóng thời tiết">${icon('X')}</button>
  </div>
  <div id="forecastData" hidden>
    <div class="conditions">
      <div><div id="nowTemp"></div><strong id="nowSummary"></strong><small id="nowRange"></small></div>
      <div class="tomorrow"><small>Ngày mai</small><strong id="tomorrowTemp"></strong>
        <span id="tomorrowSummary"></span><small id="tomorrowRain"></small></div>
    </div>
    <div class="hourHead"><strong>24 giờ tới</strong><small>${icon('Droplets')} Khả năng mưa</small>
      <button class="tool" id="prevHours" aria-label="Các giờ trước">${icon('ChevronLeft')}</button>
      <button class="tool" id="nextHours" aria-label="Các giờ tiếp theo">${icon('ChevronRight')}</button>
    </div>
    <div id="hours"></div>
    <div id="metrics"></div>
  </div>
  <div class="forecastFoot"><span id="forecastStatus" role="status"></span><span>Open-Meteo</span></div>
</section>`;

export function symbol(code:number|null,day:number|null){
  if(code==null)return 'Cloud';
  if(code===0)return day?'Sun':'Moon';
  if(code<3)return day?'CloudSun':'Moon';
  if(code<50)return 'Cloud';
  return code>=95?'CloudLightning':'CloudRain';
}
function description(code:number|null){
  if(code==null)return '—';
  if(code===0)return 'Trời quang';
  if(code<=2)return 'Có mây';
  if(code===3)return 'Nhiều mây';
  if(code<50)return 'Sương mù';
  if(code<60)return 'Mưa phùn';
  if(code<70)return 'Có mưa';
  if(code<80||code===85||code===86)return 'Tuyết rơi';
  return code>=95?'Mưa dông':'Mưa rào';
}
function value(n:number|null,unit='',digits=0){
  return n==null||!Number.isFinite(n)?'—':n.toLocaleString('vi-VN',{maximumFractionDigits:digits})+unit;
}
const temp=(n:number|null)=>value(n,'°');
function metric(glyph:Parameters<typeof icon>[0],title:string,text:string){
  const box=document.createElement('div');
  box.innerHTML=icon(glyph);
  const label=document.createElement('span'),data=document.createElement('strong');
  label.textContent=title;data.textContent=text;
  box.append(label,data);
  return box;
}

export function showReport({city,current:c,hourly:h,daily:d}:Report){
  const time=(iso:string)=>iso?.slice(11,16)||'—';
  setText('forecastPlace',city);
  $('nowTemp').innerHTML=icon(symbol(c.weather_code,c.is_day))+temp(c.temperature_2m);
  setText('nowSummary',description(c.weather_code));
  setText('nowRange','Cao '+temp(d.temperature_2m_max[0])+' · Thấp '+temp(d.temperature_2m_min[0]));
  $('tomorrowTemp').innerHTML=icon(symbol(d.weather_code[1],1))+temp(d.temperature_2m_min[1])+' – '+temp(d.temperature_2m_max[1]);
  setText('tomorrowSummary',description(d.weather_code[1]));
  setText('tomorrowRain','Mưa '+value(d.precipitation_probability_max[1],'%')+' · UV cao nhất '+value(d.uv_index_max[1],'',1));
  const hours=$('hours');
  const first=h.time.findIndex(t=>t>c.time);
  hours.replaceChildren();
  for(let i=first;i>=0 && i<Math.min(first+24,h.time.length);i++){
    const col=document.createElement('div');
    col.title=description(h.weather_code[i]);
    const label=document.createElement('span');
    label.textContent=time(h.time[i]);
    col.innerHTML=icon(symbol(h.weather_code[i],h.is_day[i]))+'<b>'+temp(h.temperature_2m[i])+'</b><small>'+value(h.precipitation_probability[i],'%')+'</small>';
    col.prepend(label);hours.append(col);
  }
  const page=(dir:number)=>hours.scrollBy({left:dir*hours.clientWidth,behavior:'smooth'});
  $('prevHours').onclick=()=>page(-1);
  $('nextHours').onclick=()=>page(1);
  hours.onwheel=e=>{
    if(Math.abs(e.deltaY)>Math.abs(e.deltaX)&&hours.scrollWidth>hours.clientWidth){
      e.preventDefault();hours.scrollLeft+=e.deltaY;
    }
  };
  const compass=['B','ĐB','Đ','ĐN','N','TN','T','TB'];
  const direction=c.wind_direction_10m==null?'':compass[Math.round(c.wind_direction_10m/45)%8];
  $('metrics').replaceChildren(
    metric('Thermometer','Cảm nhận',value(c.apparent_temperature,'°C',1)),
    metric('Sun','Chỉ số UV',value(c.uv_index,'',1)),
    metric('Droplets','Độ ẩm',value(c.relative_humidity_2m,'%')),
    metric('Wind','Gió '+direction,value(c.wind_speed_10m,' km/h',1)),
    metric('Eye','Tầm nhìn',value(c.visibility==null?null:c.visibility/1000,' km',1)),
    metric('Gauge','Áp suất',value(c.surface_pressure,' hPa')),
    metric('Sunrise','Bình minh',time(d.sunrise[0])),
    metric('Sunset','Hoàng hôn',time(d.sunset[0])),
    metric('Umbrella','Lượng mưa',value(c.precipitation,' mm',1))
  );
  setText('forecastStatus','Giờ địa phương · '+time(c.time));
  $('forecastData').hidden=false;
}
