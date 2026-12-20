import {$, change, type Snapshot} from '../shared/state';
const names={cpu:'CPU',ram:'RAM',network:'Tốc độ mạng',clock:'Đồng hồ và lịch',weather:'Thời tiết',launcher:'Launcher'};
export const moduleSettings=`
<article id="modules" hidden>
  <h1>Thanh thông tin</h1>
  <p>Chọn các mục cần hiển thị trên thanh hub.</p>
  <div class="group switches">
    ${Object.entries(names).map(([id,name])=>`<div class="row"><span>${name}</span>
       <button class="switch" id="toggle-${id}" role="switch" aria-label="${name}"></button></div>`).join('')}
  </div>
  <form class="group" id="location">
    <label for="city">Địa điểm thời tiết</label>
    <div class="row"><input id="city" maxlength="80" required placeholder="Cần Thơ"><button class="secondary" type="submit">Lưu địa điểm</button></div>
    <small>Nguồn Open-Meteo · Tự cập nhật mỗi 15 phút.</small>
  </form>
  <p class="hint" id="moduleHint"></p>
</article>`;

export function initModules(){
  for(const id of Object.keys(names))$('toggle-'+id).onclick=()=>change('toggleModule',id);
  $('location').onsubmit=e=>{
    e.preventDefault();
    void change('city',$<HTMLInputElement>('city').value);
  };
}
export function renderModules(s:Snapshot){
  const m=s.config.modules;
  for(const id of Object.keys(names) as (keyof typeof names)[]){
    $('toggle-'+id).setAttribute('aria-checked',String(m[id]));
  }
  const input=$<HTMLInputElement>('city');
  if(document.activeElement!==input)input.value=m.city;
  $('moduleHint').textContent=m.launcher&&!s.launcherRegistered?'Phím Launcher đang bị trùng. Hãy đổi ở mục Phím tắt.':'';
}
