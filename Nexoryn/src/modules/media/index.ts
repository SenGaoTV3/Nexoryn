import {listen} from '@tauri-apps/api/event';
import {invoke} from '@tauri-apps/api/core';
import {$,change,setText,type Snapshot} from '../shared/state';
import {icon} from '../shared/icons';
import {offsetLabel} from './settings';
import {getLyrics,clearLyrics,syncLyrics,type Song} from './lyrics';
import './style.css';
import {songChange} from '../island';
import {master} from '../control/level';

interface Track extends Song {
  id:string;source:string;cover:string|null;playing:boolean;rate:number;stamp:number;position:number;
  previous:boolean;next:boolean;toggle:boolean;seek:boolean;min:number;max:number;
}
type Operation='play'|'pause'|'previous'|'next'|'seek';
const button=(id:string,name:string,picture:Parameters<typeof icon>[0])=>
  `<button class="tool" id="${id}" title="${name}" aria-label="${name}">${icon(picture)}</button>`;
const controls=(prefix:string)=>`<div class="transport">
  ${button(prefix+'Previous','Bài trước','SkipBack')}
  ${button(prefix+'Toggle','Phát','Play')}
  ${button(prefix+'Next','Bài tiếp','SkipForward')}
</div>`;
const cover=(id:string)=>`<span class="cover">${icon('Music2')}<img id="${id}" hidden alt=""></span>`;
export const miniPlayer=`<div id="mini" hidden>
  ${button('musicIcon','Mở thanh điều khiển','Music2')}
  <div id="miniBar">
    <button id="expandSong" title="Mở lời bài hát" aria-label="Mở lời bài hát">
      ${cover('miniArt')}
      <div class="miniLabel"><strong id="miniTitle">Chờ phát nhạc</strong><small id="miniArtist">Windows Media</small></div>
    </button>
    ${controls('mini')}
    ${button('fold','Thu về biểu tượng','PanelTop')}
  </div>
</div>`;
export const player=`<section id="player" hidden>
  <div class="panelHead" data-drag>
    ${icon('AudioLines')}<span id="source">Windows Media</span>
    <div class="viewModes">
      ${button('toIcon','Chế độ biểu tượng','Music2')}
      ${button('toMini','Thanh điều khiển','PanelTop')}
      ${button('closePlayer','Đóng lời bài hát','X')}
    </div>
  </div>
  <div class="nowPlaying">
    <div class="record">
      ${cover('art')}
      <strong id="trackTitle"></strong><span id="artist"></span>
      <input type="range" min="0" max="0" step="100" id="seek" aria-label="Tua bài hát" disabled>
      <div class="times"><span id="elapsed">0:00</span><span id="length">0:00</span></div>
      ${controls('full')}
      <small id="mediaError" role="status"></small>
    </div>
    ${master}<div class="lyricPane">
      <div class="credit">${icon('ListMusic')}<span id="lyricKind">LRCLIB</span><button class="secondary" id="retryLyrics" hidden>Thử lại</button></div>
      <div id="lyrics" class="message"></div>
      <div class="offset">
        <label for="offset">Bù lời</label>
        <input id="offset" type="range" min="-5000" max="5000" step="100" title="Dương để hiện sớm hơn">
        <button id="resetMs" title="Đặt lại về 0 ms"></button>
      </div>
    </div>
  </div>
</section>`;

let track:Track|null=null,mode:'off'|'mini'|'full'='off',coverId='';
let polling=0,ticker=0,generation=0,offset=0,seeking=false,autoOpen=true,controlling=false;
const seek=()=>$<HTMLInputElement>('seek');
function time(ms:number){
  const seconds=Math.floor(ms/1000);
  return Math.floor(seconds/60)+':'+String(seconds%60).padStart(2,'0');
}
function repaintPosition(){
  if(!track||mode!=='full')return;
  const advance=track.playing?Math.max(0,Date.now()-track.stamp)*track.rate:0;
  const ms=seeking?+seek().value:Math.min(track.duration,track.position+advance);
  if(!seeking)seek().value=String(ms);
  seek().style.setProperty('--progress',(track.duration?ms/track.duration*100:0)+'%');
  setText('elapsed',time(ms));
  syncLyrics(ms+offset);
  if($('songTime')){
    $<HTMLProgressElement>('songTime').value=track.duration?ms/track.duration:0;
    const line=$('lyrics').querySelector('[aria-current=true]')?.textContent;
    setText('songLine',line||($('lyrics').classList.contains('plain')?'Lời thường · Mở để xem':''));
  }
}
function setImage(id:string,data:string|null){
  const img=$<HTMLImageElement>(id);
  img.removeAttribute('src');
  img.hidden=!data;
  img.onerror=()=>{img.hidden=true;img.removeAttribute('src')};
  if(data)img.src=data;
}
function sourceName(id:string){
  const names:Record<string,string>={
    spotify:'Spotify',chrome:'Google Chrome',msedge:'Microsoft Edge',firefox:'Firefox',
    brave:'Brave',vlc:'VLC',zunemusic:'Media Player'
  };
  for(const [key,name] of Object.entries(names))if(id.toLowerCase().includes(key))return name;
  return id.split('!').pop()?.split(/[\\/]/).pop()?.replace(/\.exe$/i,'')||'Windows Media';
}
let lastIdle:string|undefined;
let delay=0;
function display(t:Track|null,error=''){
  const previous=track;
  if(!t&&!previous&&lastIdle===error)return;
  lastIdle=t?undefined:error;
  track=t;
  if(mode==='mini'||mode==='off')songChange(t?.id||'',t?.title||'',!!t?.playing);
  if(!t||t.id!==previous?.id){
    clearLyrics();
    if($('songCover')){
      setImage('songCover',t?.cover??null);setText('songName',t?.title||'Chờ phát nhạc');
      setText('songArtist',t?.artist||'');setText('songLine','');$<HTMLProgressElement>('songTime').value=0;
    }
    seeking=false;
    coverId=t?.id??'';
    if(mode==='full')setImage('art',t?.cover??null);
    if(mode==='mini')setImage('miniArt',t?.cover??null);
    setText('mediaError','');
  }
  const title=t?.title||error||'Chờ phát nhạc';
  const source=sourceName(t?.source??'');
  setText('source',source);
  setText('miniTitle',title);
  setText('trackTitle',title);
  $('expandSong').title=title+' · '+source;
  $('trackTitle').title=title;
  setText('miniArtist',t?.artist||source);
  setText('artist',t?.artist||source);
  setText('length',time(t?.duration||0));
  for(const prefix of ['mini','full']){
    const toggle=$<HTMLButtonElement>(prefix+'Toggle');
    const verb=t?.playing?'Tạm dừng':'Phát';
    if(toggle.title!==verb){
      toggle.title=verb;
      toggle.setAttribute('aria-label',verb);
      toggle.innerHTML=icon(t?.playing?'Pause':'Play');
    }
    toggle.disabled=!t?.toggle;
    $<HTMLButtonElement>(prefix+'Next').disabled=!t?.next;
    $<HTMLButtonElement>(prefix+'Previous').disabled=!t?.previous;
  }
  const range=seek();
  range.disabled=!t?.seek;
  range.min=String(t?.min??0);
  range.max=String(t?.max||t?.duration||0);
  if(!t){
    setText('elapsed','0:00');
    range.style.setProperty('--progress','0%');
    $('lyrics').className='message';
    setText('lyrics',error||'Phát nhạc trên Spotify hoặc trình duyệt để xem lời.');
  }else if(mode==='full'){
    repaintPosition();
    void getLyrics(t);
  }
  if(t&&autoOpen&&mode==='mini'){autoOpen=false;void change('showPlayer')}
}
async function poll(token:number){
  try{
    const next=await invoke<Track|null>('media_state',{known:coverId});
    if(token===generation)display(next);
  }catch(error){
    if(token===generation)display(null,String(error));
  }
  if(token===generation)polling=window.setTimeout(()=>poll(token),Math.max(delay,!track?7500:mode==='full'?3000:6000));
}
function restart(){
  clearTimeout(polling);
  generation++;
  if(mode!=='off')void poll(generation);
}
async function control(action:Operation,position=0){
  if(!track||controlling)return;
  controlling=true;
  const id=track.id;
  setText('mediaError','');
  try{
    await invoke('media_control',{id,action,position});
  }catch(e){
    setText('mediaError',String(e));
    $('expandSong').title=String(e);
  }finally{
    controlling=false;
    restart();
  }
}

export function initMedia(){
  let retry=0;
  void listen('media-dirty',()=>{clearTimeout(retry);retry=window.setTimeout(restart,85)});
  window.addEventListener('pagehide',()=>{clearTimeout(retry);clearInterval(ticker);clearTimeout(polling);generation++},{once:true});
  $('musicIcon').onclick=()=>change('mediaMode','mini');
  $('expandSong').onclick=()=>change('player');
  $('fold').onclick=()=>change('mediaMode','icon');
  $('toMini').onclick=async()=>{await change('mediaMode','mini');await change('compact')};
  $('toIcon').onclick=async()=>{await change('mediaMode','icon');await change('compact')};
  $('closePlayer').onclick=()=>change('compact');
  for(const prefix of ['mini','full']){
    $(prefix+'Toggle').onclick=()=>control(track?.playing?'pause':'play');
    $(prefix+'Next').onclick=()=>control('next');
    $(prefix+'Previous').onclick=()=>control('previous');
  }
  const range=seek();
  range.oninput=()=>{seeking=true;repaintPosition()};
  range.onchange=()=>{seeking=false;void control('seek',+range.value)};
  range.onpointercancel=()=>{seeking=false};
  const slider=$<HTMLInputElement>('offset');
  slider.oninput=()=>{
    offset=+slider.value;
    slider.style.setProperty('--progress',(50+offset/100)+'%');
    setText('resetMs',offsetLabel(offset));
    repaintPosition();
  };
  slider.onchange=()=>change('lyricsOffset',+slider.value);
  $('resetMs').onclick=()=>change('lyricsOffset',0);
}
let previousMode='';
export function renderMedia(s:Snapshot){
  delay=s.performance==='balanced'?0:7000;
  const m=s.config.modules;
  $('mini').hidden=!m.media;
  $('musicIcon').hidden=m.mediaMode!=='icon';
  $('miniBar').hidden=m.mediaMode==='icon';
  if(previousMode!==m.mediaMode){
    previousMode=m.mediaMode;
    autoOpen=m.mediaMode==='lyrics';
  }
  offset=m.lyricsOffset;
  const slider=$<HTMLInputElement>('offset');
  slider.value=String(offset);
  slider.style.setProperty('--progress',(50+offset/100)+'%');
  setText('resetMs',offsetLabel(offset));
  const next=!m.media||!s.visible?'off':s.view==='player'?'full':s.view==='compact'&&m.mediaMode!=='icon'?'mini':'off';
  if(mode===next){repaintPosition();return}
  mode=next;
  clearInterval(ticker);
  if(mode!=='full')clearLyrics();
  if(mode==='off')display(null);
  if(mode==='full'){
    autoOpen=false;
    ticker=window.setInterval(()=>{if(track?.playing&&!seeking)repaintPosition()},$('songTime')?500:150);
  }
  restart();
}
