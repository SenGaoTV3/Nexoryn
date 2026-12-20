import {icon} from '../shared/icons';
import {$,change,setText,type Snapshot} from '../shared/state';
export const discordModes=`<div class="tabs" id="discordModes">
  <button data-mode="discord">Âm thanh</button><button data-mode="stream">Xem stream</button>
</div>`;
export const controls=`<div id="discordControls">
  <div class="voiceKeys">
    <button data-chord="mic">${icon('Mic')}<strong>Mic</strong><span id="keyMic"></span></button>
    <button data-chord="deafen">${icon('Headphones')}<strong>Tai nghe</strong><span id="keyDeafen"></span></button>
  </div>
  <p id="discordFeedback" role="status"></p>
  <button id="configureVoice" class="textBtn">${icon('Keyboard')}Cài đặt phím Discord</button>
</div>`;
export const discordSettings=`
<h3>Discord</h3>
<p>Dùng phím tắt toàn cục đã đặt trong Discord desktop. Để trống nếu chưa cấu hình.</p>
<div class="group">
  <label class="row">Bật / tắt mic<input id="mic" maxlength="22" placeholder="Ctrl+Shift+M" autocapitalize="off"></label>
  <label class="row">Bật / tắt tai nghe<input id="deafen" maxlength="22" placeholder="Ctrl+Shift+D"></label>
</div>
<button id="saveKeys" class="secondary">Lưu phím Discord</button>`;

export function initDiscord(){
  for(const b of document.querySelectorAll<HTMLButtonElement>('[data-chord]')){
    b.onclick=async()=>{
      const s=await change('discordKey',b.dataset.chord);
      setText('discordFeedback',s?.warning||'Đã gửi phím. Kiểm tra trạng thái trong Discord.');
    };
  }
}
export function renderDiscord({config:{services:o},warning}:Snapshot){
  setText('keyMic',o.mic||'Chưa đặt');
  setText('keyDeafen',o.deafen||'Chưa đặt');
  setText('discordFeedback',warning||'Trạng thái mic và người nói hiển thị trong Discord khi có quyền.');
}
