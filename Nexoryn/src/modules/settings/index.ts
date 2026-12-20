import { $, change, type Snapshot, type Appearance } from '../shared/state';
import { icon, wordmark } from '../shared/icons';
import { shortcuts, initKeys, renderKeys } from '../shortcuts';
import {mediaSettings,initMediaSettings,renderMediaSettings} from '../media/settings';
import './style.css';
import {editor,initDesign,renderDesign} from '../theme/editor';
import {serviceSettings} from '../services/settings';
import {taskbarSettings} from '../taskbar';
import {moduleSettings,initModules,renderModules} from './modules';

export const settings = `
  <section id="settings" hidden>
    <aside>
      ${wordmark}
      <h2>Cài đặt</h2>
      <nav aria-label="Cài đặt">
        <button data-page="look" aria-pressed="true">${icon('Layers')}Giao diện</button>
        <button data-page="design">${icon("Layers")}Theme và bố cục</button><button data-page="modules">${icon('LayoutGrid')}Thanh thông tin</button>
        <button data-page="music">${icon('Headphones')}Nhạc và âm thanh</button>
        <button data-page="taskbar">${icon('PanelTop')}Taskbar và khay</button>
        <button data-page="integrations">${icon('AppWindow')}Dock và dịch vụ</button>
        <button data-page="window">${icon('PanelsTopLeft')}Cửa sổ</button>
        <button data-page="keys">${icon('Keyboard')}Phím tắt</button>
      </nav>
      <button id="back">${icon('ArrowLeft')}Về thanh hub</button>
      <button id="quit">${icon('Power')}Thoát Nexoryn</button>
    </aside>
    <div class="content">
      <header data-drag>
        <span id="saved"></span>
        <button class="tool" id="minimize" title="Ẩn vào khay hệ thống" aria-label="Ẩn hub">${icon('Minus')}</button>
        <button class="tool" id="close" title="Thu gọn (Esc)" aria-label="Thu gọn">${icon('X')}</button>
      </header>
      <div class="scroll">
        <article id="look">
          <h1>Giao diện</h1>
          <p>Điều chỉnh độ mờ và kiểu chữ trên hub.</p>
          <div class="preview">
            <div id="sample"><span>Aa</span><div>Nexoryn<small id="sampleText"></small></div></div>
          </div>
          <div class="group">
            <label class="row" for="opacity">${icon('Droplets')}Độ mờ nền
              <input type="range" id="opacity" min="20" max="95"><output id="opacityText"></output>
            </label>
            <label class="row" for="font">${icon('Type')}Phông chữ
              <select id="font"><option>Segoe UI</option><option>Segoe UI Variable</option><option>Inter</option><option>SF Pro</option><option>Arial</option><option>Tahoma</option><option>Consolas</option></select>
            </label>
            <label class="row" for="size">${icon('Scan')}Cỡ chữ
              <input type="range" id="size" min="12" max="17"><output id="sizeText"></output>
            </label>
          </div>
          <button id="defaults" class="textBtn">${icon('RefreshCw')}Khôi phục giao diện mặc định</button>
        </article>
        <article id="window" hidden>
          <h1>Cửa sổ</h1>
          <p>Chọn cách hub hoạt động trên màn hình.</p>
          <div class="group">
            <div class="row"><div><h3>Luôn nổi trên cùng</h3><small>Giữ hub phía trên các cửa sổ khác.</small></div>
              <button class="switch" id="top" role="switch" aria-label="Luôn nổi trên cùng"></button>
            </div>
            <div class="row"><div><h3>Bấm xuyên</h3><small id="clickHint"></small></div>
              <button class="switch" id="through" role="switch" aria-label="Bấm xuyên"></button>
            </div>
            <div class="row"><div><h3>Thanh trên cùng</h3><small>Cố định sát mép trên. Bấm logo để mở Cài đặt.</small></div>
              <button class="secondary" id="center">${icon('Scan')}Màn hình chính</button>
            </div>
          </div>
          <p class="hint">Nhấp trái vào biểu tượng Nexoryn trong khay hệ thống để trở về Cài đặt và tắt bấm xuyên.</p>
        </article>
        ${editor}${serviceSettings}
        ${taskbarSettings}
        ${mediaSettings}
        ${moduleSettings}
        ${shortcuts}
        <div role="status" id="notice"></div>
      </div>
    </div>
  </section>`;

const input=(id:string)=>$(id) as HTMLInputElement;
function preview(a:Appearance){
  const root=document.documentElement.style;
  root.setProperty('--opacity',String(a.opacity / 100));
  root.setProperty('--font',a.font);
  root.setProperty('--size',a.fontSize+'px');
  $('opacityText').textContent=a.opacity+'%';
  $('sizeText').textContent=a.fontSize+' px';
  $('sampleText').textContent=a.font+'  ·  '+a.fontSize+' px';
  for(const id of ['size','opacity']){
    const el=input(id);
    el.style.setProperty('--progress',((+el.value- +el.min)/(+el.max- +el.min)*100)+'%');
  }
}
export function initSettings(){
  initDesign();initKeys();initModules();initMediaSettings();
  const pages=document.querySelectorAll<HTMLButtonElement>('nav button');
  for(const btn of pages) btn.onclick=()=>{
    for(const item of pages){
      item.setAttribute('aria-pressed',String(item===btn));
      $(item.dataset.page!).hidden=item!==btn;
    }
  };
  const values=()=>({opacity:+input('opacity').value,font:input('font').value,fontSize:+input('size').value});
  for(const id of ['font','size','opacity']){
    input(id).oninput=()=>preview(values());
    input(id).onchange=()=>change('appearance',values());
  }
  $('defaults').onclick=()=>change('appearance',{font:'Segoe UI',fontSize:14,opacity:78});
  $('back').onclick=$('close').onclick=()=>change('compact');
  $('minimize').onclick=()=>change('hide');
  $('quit').onclick=()=>change('quit');
  $('top').onclick=()=>change('toggleTop');
  $('through').onclick=()=>change('toggleClick');
  $('center').onclick=()=>change('center');

}
export function renderSettings(s:Snapshot){
  const a=s.config.appearance;
  input('font').value=a.font;
  input('size').value=String(a.fontSize);
  input('opacity').value=String(a.opacity);
  preview(a);
  $('top').setAttribute('aria-checked',String(s.config.alwaysOnTop));
  $('through').setAttribute('aria-checked',String(s.config.clickThrough));
  $('clickHint').textContent=s.registered?'Bật hoặc tắt bằng '+s.config.shortcut+'.':'Dùng biểu tượng Nexoryn ở khay hệ thống.';
  $('notice').textContent=s.warning||(!s.registered?'Phím tắt chưa hoạt động. Chọn lại ở mục Phím tắt.':'');
  $('saved').textContent=s.config.clickThrough?'Đang bấm xuyên': s.warning?'Kiểm tra cài đặt':'Tự động lưu';
  renderDesign(s);renderKeys(s);renderModules(s);renderMediaSettings(s);
}
