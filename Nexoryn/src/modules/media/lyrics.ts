import {invoke} from '@tauri-apps/api/core';
import {$,setText} from '../shared/state';

export interface Song {title:string;artist:string;album:string;duration:number}
type Result={kind:'synced';lines:[number,string][]}|{kind:'plain';text:string}|{kind:'instrumental'|'missing'};
let lines:[number,string][]=[];
let current=-1,key='',request=0;
let lastTime=0;

export function syncLyrics(ms:number){
  lastTime=ms;
  if(!lines.length)return;
  let lo=0,hi=lines.length;
  while(lo<hi){
    const mid=(lo+hi)>>>1;
    if(lines[mid][0]<=ms)lo=mid+1;
    else hi=mid;
  }
  const next=lo-1;
  if(next===current)return;
  const container=$('lyrics');
  container.children[current]?.removeAttribute('aria-current');
  current=next;
  const row=container.children[current] as HTMLElement|undefined;
  row?.setAttribute('aria-current','true');
  container.scrollTop=row?row.offsetTop-(container.clientHeight-row.offsetHeight)/2:0;
}

export function clearLyrics(){
  if(!key)return;
  request++;
  key='';
  lines=[];
  current=-1;
  $('lyrics').replaceChildren();
  $('retryLyrics').hidden=true;
  $('retryLyrics').onclick=null;
  setText('lyricKind','LRCLIB');
}
export async function getLyrics(song:Song){
  const id=JSON.stringify([song.title,song.artist,song.album,Math.round(song.duration/1000)]);
  if(id===key)return;
  clearLyrics();
  key=id;
  const token=++request;
  const box=$('lyrics');
  box.className='message';
  box.scrollTop=0;
  if(!song.artist||!song.title){
    box.textContent='Nguồn phát chưa cung cấp đủ tên bài và nghệ sĩ.';
    return;
  }
  if(song.duration<=0){
    box.textContent='Chưa có thời lượng từ nguồn phát để đối chiếu lời.';
    return;
  }
  box.textContent='Đang tìm lời trên LRCLIB…';
  try{
    const result=await invoke<Result>('lyrics',{song:{title:song.title,artist:song.artist,album:song.album,duration:song.duration}});
    if(token!==request)return;
    if(result.kind==='synced'){
      lines=result.lines;
      setText('lyricKind','LRCLIB  ·  Đồng bộ');
      box.className='synced';
      box.replaceChildren(...lines.map(([,text])=>{
        const line=document.createElement('p');
        line.textContent=text||'♪';
        return line;
      }));
      syncLyrics(lastTime);
    }else if(result.kind==='plain'){
      setText('lyricKind','LRCLIB  ·  Lời thường, không đồng bộ');
      box.className='plain';
      box.textContent=result.text;
    }else box.textContent=result.kind==='instrumental'?'Nhạc không lời':'Chưa có lời phù hợp với bản này.';
  }catch{
    if(token!==request)return;
    box.textContent='Không kết nối được LRCLIB.';
    $('retryLyrics').hidden=false;
    $('retryLyrics').onclick=()=>{clearLyrics();void getLyrics(song)};
  }
}
