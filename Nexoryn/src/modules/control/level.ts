import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { icon } from '../shared/icons';
import { $, setText } from '../shared/state';
export const master =
  '<div id="masterQuick"><button id="masterMute" aria-label="Bật hoặc tắt tiếng">' +
  icon('Volume2') +
  '</button><input id="masterRange" type="range" aria-label="Âm lượng tổng" min="0" max="100"><span id="masterValue">—</span></div>';
export function initLevel() {
  const range = $<HTMLInputElement>('masterRange');
  let muted = false,
    timer = 0;
  function paint([level, m]: [number, boolean]) {
    if (!range.matches(':active')) range.value = String(level);
    range.style.setProperty('--progress', range.value + '%');
    setText('masterValue', range.value + '%');
    muted = m;
    $('masterMute').innerHTML = icon(m ? 'VolumeX' : 'Volume2');
  }
  const send = (value?: number, muted?: boolean) =>
    invoke<[number, boolean]>('master_level', { value, muted })
      .then(paint)
      .catch(() => setText('masterValue', 'N/A'));
  void listen<[number, boolean]>('level', (e) => paint(e.payload));
  range.oninput = () => {
    clearTimeout(timer);
    timer = window.setTimeout(() => send(+range.value), 30);
  };
  $('masterMute').onclick = () => send(undefined, !muted);
  void send();
}
