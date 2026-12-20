export const youtubeModes=`<div class="tabs" id="youtubeModes">
  <button data-mode="youtube">Web</button><button data-mode="video">Video gọn</button>
</div>`;
export const youtubeSettings=`
<h3>YouTube</h3>
<div class="group">
  <label class="row">Chiều rộng ô video<select id="youtubeWidth">
    ${[560,800,1040,1280].map(w=>'<option value="'+w+'">'+w+' px</option>').join('')}
  </select></label>
  <div class="row">Phổ âm thanh<button id="spectrum" class="switch" role="switch" aria-label="Phổ âm thanh"></button></div>
</div>`;
