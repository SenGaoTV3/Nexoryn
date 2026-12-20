import {$, change, type Snapshot} from '../shared/state';
import {icon} from '../shared/icons';

export const shortcuts = `
  <article id="keys" hidden>
    <h1>Phím tắt</h1>
    <p>Điều khiển hub ngay cả khi cửa sổ khác đang được chọn.</p>
    <div class="group">
      <div class="row">
        <div><h3>Bật / tắt bấm xuyên</h3><small id="registered"></small></div>
        <div class="keys"><kbd>Ctrl</kbd>+<kbd>Shift</kbd>+
          <select id="key" aria-label="Chữ cái cho phím tắt">
            ${Array.from('ABCDEFGHIJKLMNOPQRSTUVWXYZ', k=>'<option>'+k+'</option>').join('')}
          </select>
        </div>
      </div>
      <div class="row">
        <button class="secondary" id="retry">${icon('RefreshCw')}Đăng ký lại</button>
        <button class="secondary" id="defaultKey">Dùng Ctrl + Shift + H</button>
      </div>
    </div>
    <div class="group"><div class="row"><div><h3>Tìm ứng dụng</h3><small id="launchStatus"></small></div>
      <select id="launchKey" aria-label="Phím tắt Launcher">
        ${['Ctrl+Space','Alt+Space','Ctrl+Alt+Space','Ctrl+Shift+Space','Alt+Shift+Space'].map(k=>'<option>'+k+'</option>').join('')}
      </select>
      <button id="retryLaunch" aria-label="Đăng ký lại Launcher" class="tool" title="Đăng ký lại">${icon('RefreshCw')}</button>
    </div></div>
    <p class="hint">Nếu không dùng được phím tắt, nhấp trái vào biểu tượng Nexoryn trong khay hệ thống để tắt bấm xuyên và mở Cài đặt.</p>
  </article>`;

export function initKeys(){
  const launch=$<HTMLSelectElement>('launchKey');
  $('retryLaunch').onclick=launch.onchange=()=>change('launcherShortcut',launch.value);
  const key=$<HTMLSelectElement>('key');
  key.onchange=()=>change('shortcut','Ctrl+Shift+'+key.value);
  $('retry').onclick=()=>change('shortcut','Ctrl+Shift+'+key.value);
  $('defaultKey').onclick=()=>change('shortcut','Ctrl+Shift+H');
}

export function renderKeys(s:Snapshot){
  const m=s.config.modules;
  $<HTMLSelectElement>('launchKey').value=m.launcherShortcut;
  $('retryLaunch').hidden=!m.launcher||s.launcherRegistered;
  $('launchStatus').textContent=!m.launcher?'Đã tắt':s.launcherRegistered?'Đã đăng ký trên Windows':'Trùng hoặc không khả dụng';
  $<HTMLSelectElement>('key').value=s.config.shortcut.slice(-1);
  $('registered').textContent=s.registered?'Đã đăng ký trên Windows':'Chưa đăng ký được phím này';
  $('retry').hidden=s.registered;
  $<HTMLButtonElement>('defaultKey').disabled=s.config.shortcut==='Ctrl+Shift+H' && s.registered;
}
