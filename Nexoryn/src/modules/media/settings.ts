import {$,change,type Snapshot} from '../shared/state';

export const mediaSettings=`
<article id="music" hidden>
  <h1>Nhạc và âm thanh</h1>
  <p>Điều khiển phiên phát hiện tại của Windows.</p>
  <div class="group">
    <div class="row"><div><h3>Media / Spotify</h3></div>
      <button class="switch" id="mediaEnabled" role="switch" aria-label="Media"></button></div>
    <label class="row" for="mediaMode">Chế độ mặc định
      <select id="mediaMode">
        <option value="icon">Biểu tượng</option>
        <option value="mini">Thanh điều khiển</option>
        <option value="lyrics">Bảng lời bài hát</option>
      </select>
    </label>
    <label class="row" for="islandMode">Dynamic Island
      <select id="islandMode">
        <option value="auto">Tự động</option>
        <option value="playing">Luôn hiện khi có nhạc</option>
        <option value="always">Luôn hiện</option>
      </select>
    </label>
    <label class="row" for="offsetSetting">Bù thời gian lời
      <input type="range" min="-5000" max="5000" step="100" id="offsetSetting">
      <output id="settingMs"></output>
    </label>
    <div class="row"><div><h3>Bộ trộn âm lượng</h3><small>Thiết bị phát mặc định và các ứng dụng.</small></div>
      <button class="switch" id="mixerEnabled" role="switch" aria-label="Bộ trộn âm lượng"></button>
    </div>
  </div>
  <p class="hint">Giá trị dương hiển thị lời sớm hơn. Khi mở bảng lời, Nexoryn gửi tên bài, nghệ sĩ, album và thời lượng cho LRCLIB để tìm lời phù hợp.</p>
</article>`;
export function offsetLabel(ms:number){
  return (ms>0?'+':'')+ms+' ms';
}
export function initMediaSettings(){
  $('mediaEnabled').onclick=()=>change('toggleModule','media');
  $('mixerEnabled').onclick=()=>change('toggleModule','mixer');
  const mode=$<HTMLSelectElement>('mediaMode');
  mode.onchange=()=>change('mediaMode',mode.value);
  const island=$<HTMLSelectElement>('islandMode');
  island.onchange=()=>change('islandMode',island.value);
  const range=$<HTMLInputElement>('offsetSetting');
  range.oninput=()=>{
    range.style.setProperty('--progress',(50+Number(range.value)/100)+'%');
    $('settingMs').textContent=offsetLabel(+range.value);
  };
  range.onchange=()=>change('lyricsOffset',+range.value);
}
export function renderMediaSettings(s:Snapshot){
  const m=s.config.modules;
  $('mediaEnabled').setAttribute('aria-checked',String(m.media));
  $('mixerEnabled').setAttribute('aria-checked',String(m.mixer));
  $<HTMLSelectElement>('mediaMode').value=m.mediaMode;
  $<HTMLSelectElement>('islandMode').value=m.islandMode;
  $<HTMLInputElement>('offsetSetting').value=String(m.lyricsOffset);
  $('offsetSetting').style.setProperty('--progress',(50+m.lyricsOffset/100)+'%');
  $('settingMs').textContent=offsetLabel(m.lyricsOffset);
}
