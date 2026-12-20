import { invoke } from '@tauri-apps/api/core';
import { $, change, setText, type Snapshot } from '../shared/state';
import { paint } from '.';
import type { Desktop, Theme } from './types';
import { icon } from '../shared/icons';

const presets = { obsidian: 'Obsidian Glass', classic: 'Classic', minimal: 'Minimal' };
const sides: Record<string, string> = {
  left: 'Trái',
  center: 'Giữa',
  right: 'Phải',
  panel: 'Trung tâm',
  desktop: 'Desktop',
  icon: 'Biểu tượng',
  hidden: 'Ẩn',
};
const labels: Record<string, string> = {
  workspace: 'Workspace',
  clock: 'Đồng hồ',
  search: 'Tìm kiếm',
  running: 'Ứng dụng',
  meters: 'CPU và RAM',
  network: 'Lưu lượng',
  weather: 'Thời tiết',
  volume: 'Loa',
  link: 'Kết nối',
  battery: 'Pin',
  media: 'Media',
  specs: 'Thông tin máy',
  tray: 'Khay hệ thống',
};
const select = (key: string, title: string, options: Record<string, string>) =>
  '<label class="row">' +
  title +
  '<select data-option="' +
  key +
  '">' +
  Object.entries(options)
    .map(([v, l]) => '<option value="' + v + '">' + l + '</option>')
    .join('') +
  '</select></label>';
const tick = (key: string, label: string) =>
  '<label class="row">' + label + '<input type="checkbox" data-option="' + key + '"></label>';
const slider = (key: string, label: string, min: number, max: number) =>
  '<label class="row">' +
  label +
  '<input type="range" data-option="' +
  key +
  '" min="' +
  min +
  '" max="' +
  max +
  '"><output></output></label>';
const text = (key: string, label: string) =>
  '<label class="row">' + label + '<input type="text" data-option="' + key + '"></label>';
export const editor = `
<article id="design" hidden><h1>Obsidian Glass</h1>
 <p>Xem trước trong bảng này. Bấm Áp dụng để lưu bố cục cho desktop.</p>
 <div class="editBar"><button class="secondary" id="saveDesign">Áp dụng</button><button id="resetDesign">Mặc định</button><button id="importTheme">Nhập JSON</button><button id="exportTheme">Xuất JSON</button><input type="file" hidden accept=".json" id="themeFile"></div>
 <div id="designNote" role="status"></div>
 <div class="group">
 ${select('preset', 'Giao diện', presets)}
 ${tick('neutral', 'Kính trung tính · không nhuộm nền')}
 ${['accent', 'background', 'text'].map((id, i) => '<label class="row">' + ['Điểm nhấn', 'Nền kính', 'Chữ'][i] + '<input type="color" data-option="' + id + '"></label>').join('')}
 ${slider('blur', 'Độ nhòe', 0, 20)}${slider('border', 'Viền (%)', 0, 50)}${tick('shadow', 'Bóng đổ')}
 ${slider('height', 'Cao thanh trên', 40, 64)}${slider('margin', 'Chiều cao bổ sung', 0, 16)}${slider('radius', 'Bo góc bảng nhạc', 0, 999)}${slider('island', 'Dynamic Island', 340, 500)}
 ${select('motion', 'Chuyển động', { full: 'Đầy đủ', balanced: 'Cân bằng', reduced: 'Giảm', none: 'Tắt' })}${slider('speed', 'Tốc độ (%)', 50, 200)}
 </div>
 <label class="row">Màn hình sử dụng<select id="barDisplay"></select></label>
 <h3>Thanh trên cùng</h3><p>Kéo hàng để sắp xếp. Mục thiếu chỗ vẫn có trong Trung tâm điều khiển.</p>
 <div id="placement" class="group"></div>
 <div class="group">${slider('workspaces', 'Số desktop tối đa', 1, 12)}${text('names', 'Tên / biểu tượng, cách bằng dấu phẩy')}</div>
 <h3>Dock</h3><div class="group">
 ${tick('splitDock', 'Tách Dock · Windows bên trái, dịch vụ bên phải')}
 ${select('dockEdge', 'Cạnh khi gộp', { left: 'Trái', right: 'Phải', bottom: 'Dưới' })}
 ${select('dockMode', 'Ẩn Dock', { normal: 'Theo mục Dock và dịch vụ', smart: 'Khi bị che', fullscreen: 'Khi toàn màn hình' })}
 ${slider('dockWidth', 'Chiều rộng', 56, 88)}${slider('icon', 'Biểu tượng', 22, 40)}${slider('magnify', 'Phóng to (%)', 100, 160)}
 ${text('customApps', 'Ghim tên ứng dụng từ Launcher, phân cách bằng |')}
 </div>
 <h3>Widget desktop</h3><div class="group">${tick('widgets', 'Hiện lớp widget')}
 <label class="row">Lối tắt ứng dụng<select id="shortcutChoice"><option value="">Chọn ứng dụng để thêm…</option></select></label><div id="shortcutList"></div>
 <p>Tắt khóa để kéo. Giữ Alt để bỏ căn tự động. Bật khóa để bấm mở ứng dụng.</p>${tick('locked', 'Khóa vị trí · tắt để kéo')}${tick('through', 'Bấm xuyên khi khóa')}
 ${slider('grid', 'Lưới căn chỉnh', 1, 64)}${slider('widgetScale', 'Tỉ lệ (%)', 60, 160)}${slider('widgetOpacity', 'Độ hiện (%)', 20, 100)}
 ${tick('clock', 'Đồng hồ')}${tick('seconds', 'Hiển thị giây')}${tick('hour12', 'Định dạng 12 giờ')}${tick('lunar', 'Ngày âm')}${tick('holidays', 'Ngày lễ')}
 ${tick('meters', 'Biểu đồ hệ thống')}${tick('gpu', 'GPU')}<label class="row">Bộ xử lý đồ họa<select data-option="adapter" id="adapterList"></select></label>
 ${tick('traffic', 'Tốc độ mạng')}${tick('battery', 'Pin')}${tick('storage', 'Mức dùng ổ D')}${tick('uptime', 'Thời gian hoạt động')}${tick('song', 'Media và lời bài hát')}
 </div>
 <h3>Hiệu năng</h3><div class="group">
 ${select('profile', 'Chế độ', { balanced: 'Balanced', performance: 'Performance', gaming: 'Gaming', battery: 'Battery Saver' })}
 ${tick('autoGame', 'Gaming khi toàn màn hình hoặc chạy ứng dụng')}
 ${text('gameApps', 'Tên tệp .exe, cách bằng dấu phẩy')}${tick('gameHide', 'Ẩn thanh trên khi chơi game')}
 ${select('autoBattery', 'Tự tiết kiệm pin', { off: 'Tắt', low: 'Pin ≤ 20%', unplugged: 'Khi dùng pin' })}
 </div></article>`;
let draft: Desktop,
  last = '',
  modified = false,
  currentPositions = '';
function preview() {
  modified = true;
  paint(draft.theme, draft.profile);
  setText('designNote', 'Đang xem trước · Chưa lưu');
}
function layout() {
  const rows = $('placement');
  let source = -1;
  rows.replaceChildren(
    ...draft.theme.layout.map((pair, i) => {
      const [side, key] = pair.split(':');
      const row = document.createElement('div');
      row.className = 'row';
      row.draggable = true;
      const options = { ...sides };

      if (!['clock', 'network', 'media', 'meters'].includes(key)) delete options.desktop;
      row.innerHTML = icon('Layers') + select('', labels[key], options);
      const menu = row.querySelector('select')!;
      menu.removeAttribute('data-option');
      menu.value = side;
      menu.onchange = () => {
        draft.theme.layout[i] = menu.value + ':' + key;
        preview();
      };
      row.ondragstart = () => {
        source = i;
      };
      row.ondragover = (e) => e.preventDefault();
      row.ondrop = (e) => {
        e.preventDefault();
        if (source < 0) return;
        const list = draft.theme.layout;
        list.splice(i, 0, ...list.splice(source, 1));
        layout();
        preview();
      };
      return row;
    }),
  );
}
function shortcuts() {
  $('shortcutList').replaceChildren(
    ...draft.shortcuts.map((name) => {
      const b = document.createElement('button');
      b.className = 'secondary';
      b.textContent = name + '  ×';
      b.title = 'Gỡ khỏi desktop';
      b.onclick = () => {
        draft.shortcuts = draft.shortcuts.filter((x) => x !== name);
        shortcuts();
        preview();
      };
      return b;
    }),
  );
}
function fill() {
  shortcuts();
  for (const el of document.querySelectorAll<HTMLInputElement>('[data-option]')) {
    const k = el.dataset.option!;
    const target = (k in draft.theme ? draft.theme : draft) as unknown as Record<string, unknown>;
    const v = target[k];
    if (typeof v === 'boolean') el.checked = v;
    else el.value = Array.isArray(v) ? v.join(k === 'names' ? ',' : '|') : String(v);
    const range = () => {
      if (el.type === 'range') {
        el.nextElementSibling!.textContent = el.value;
        el.style.setProperty(
          '--progress',
          (100 * (+el.value - Number(el.min))) / (Number(el.max) - Number(el.min)) + '%',
        );
      }
    };
    range();
    if (k === 'background') el.disabled = draft.theme.neutral;
    el.oninput = () => {
      if (k === 'neutral')
        document.querySelector<HTMLInputElement>('[data-option=background]')!.disabled = el.checked;
      target[k] =
        typeof v === 'boolean'
          ? el.checked
          : typeof v === 'number'
            ? +el.value
            : Array.isArray(v)
              ? el.value
                  .split(k === 'names' ? ',' : '|')
                  .map((x) => x.trim())
                  .filter((x) => x || k === 'names')
              : el.value;
      range();
      preview();
    };
  }
  layout();
}
export function initDesign() {
  const apps = $<HTMLSelectElement>('shortcutChoice');
  apps.onfocus = async () => {
    if (apps.length === 1)
      for (const x of await invoke<{ name: string }[]>('catalog')) apps.add(new Option(x.name, x.name));
  };
  apps.onchange = () => {
    const name = apps.value;
    apps.selectedIndex = 0;
    if (!name || draft.shortcuts.includes(name)) return;
    if (draft.shortcuts.length >= 24) {
      setText('designNote', 'Tối đa 24 lối tắt');
      return;
    }
    draft.shortcuts.push(name);
    shortcuts();
    preview();
  };
  const display = $<HTMLSelectElement>('barDisplay');
  void invoke<{ key: string; items: { key: string; x: number; y: number; width: number; height: number }[] }>(
    'screen_info',
  ).then((data) => {
    for (const [i, m] of data.items.entries())
      display.add(
        new Option(i + 1 + ' · ' + m.width + ' × ' + m.height, String(i), false, m.key === data.key),
      );
    display.onchange = () => {
      const m = data.items[+display.value];
      void change('display', [m.x + 1, m.y + 1]);
    };
  });
  const note = (msg: unknown) => setText('designNote', String(msg));
  $('saveDesign').onclick = async () => {
    const result = await change('desktop', draft);
    if (result?.warning) {
      note(result.warning);
      return;
    }
    if (result) {
      modified = false;
      last = '';
      renderDesign(result);
      note('Đã áp dụng');
    }
  };
  $('resetDesign').onclick = async () => {
    draft.theme = await invoke<Theme>('theme_file');
    draft.positions = {};
    fill();
    preview();
  };
  $('importTheme').onclick = () => $('themeFile').click();
  const file = $<HTMLInputElement>('themeFile');
  file.onchange = async () => {
    const f = file.files?.[0];
    file.value = '';
    if (!f) return;
    try {
      if (f.size > 16384) throw Error('Tệp vượt 16 KB');
      draft.theme = await invoke<Theme>('parse_theme', { text: await f.text() });
      fill();
      preview();
    } catch (e) {
      note(e);
    }
  };
  $('exportTheme').onclick = () =>
    invoke('theme_file', { theme: draft.theme })
      .then(() => note('Đã xuất theme vào thư mục Themes trên ổ D'))
      .catch(note);
  void invoke<string[]>('adapters')
    .then((names) => {
      const el = $<HTMLSelectElement>('adapterList');
      el.replaceChildren(...names.map((name, i) => new Option(name, String(i))));
      el.value = String(draft?.adapter || 0);
    })
    .catch(() => {});
}
export function renderDesign(s: Snapshot) {
  const d = s.config.desktop;
  const key = JSON.stringify(d);
  if (modified) {
    if (draft.positions && currentPositions === JSON.stringify(draft.positions))
      draft.positions = d.positions;
    paint(draft.theme, draft.profile);
    return;
  }
  if (key === last) return;
  last = key;
  draft = structuredClone(d);
  currentPositions = JSON.stringify(d.positions);
  fill();
}
