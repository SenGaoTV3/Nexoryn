function nexorynPlayer(compact, spectrum) {
  if (location.hostname !== 'www.youtube.com') return;
  window.__nexorynRelease?.();
  if (!compact) return;
  const style = document.createElement('style');
  style.textContent = `
    html.nx-compact, html.nx-compact body {overflow:hidden!important;background:#000!important}
    html.nx-compact body *:has(#movie_player) {
      transform:none!important; contain:none!important; overflow:visible!important;
      clip-path:none!important; isolation:auto!important; z-index:auto!important;
    }
    html.nx-compact #movie_player:not(:fullscreen) {
      position:fixed!important; top:0!important;left:0!important;
      width:100vw!important; height:calc(100vh - ${spectrum?44:0}px)!important;
      z-index:2147483645!important; background:black!important;
    }
    html.nx-compact #movie_player video.html5-main-video {
      inset:0!important;width:100%!important;height:100%!important;object-fit:contain!important;
    }
    html.nx-compact #movie_player .ytp-chrome-bottom {
      width:calc(100% - 24px)!important;left:12px!important;
    }
    html.nx-compact #movie_player .ytp-progress-bar-container {left:0!important;right:0!important;}
  `;
  document.head.append(style);
  const strip = document.createElement('canvas');
  strip.width = 800; strip.height = 44;
  strip.setAttribute('role','img');
  strip.style.cssText='display:block;position:fixed;left:0;bottom:0;width:100vw;height:44px;background:#0b1826;z-index:2147483646;pointer-events:none';
  const ctx = strip.getContext('2d');
  const gradient = ctx.createLinearGradient(0,0,800,0);
  gradient.addColorStop(0,'#65e3b1');
  gradient.addColorStop(.55,'#6ad8fb');
  gradient.addColorStop(1,'#b6a4fa');
  let video, context, stream, analyser, data, source, last = '', silent = 0, frame;
  const hint = message => {
    if (last === message) return;
    last=message;
    strip.setAttribute('aria-label',message);
    ctx.clearRect(0,0,800,44);
    ctx.font='14px Segoe UI';ctx.textAlign='center';ctx.fillStyle='#c7d4df';
    ctx.fillText(message,400,27);
  };
  function stop() {
    clearInterval(frame);
    source?.disconnect();
    stream?.getTracks().forEach(t=>t.stop());
    context?.close().catch(()=>{});
    video=context=stream=source=analyser=null;
    silent=0;
  }
  function draw() {
    if (!video || video.paused || video.ended) return hint('Đã tạm dừng');
    if (!analyser || context.state!=='running') return hint('Chưa có tín hiệu phổ âm thanh');
    analyser.getByteFrequencyData(data);
    const n=64, hz=context.sampleRate/analyser.fftSize;
    let peak=0;
    ctx.clearRect(0,0,800,44);ctx.fillStyle=gradient;
    for(let i=0;i<n;i++){
      const edge=k=>Math.max(1,Math.round(40*Math.pow(450,k/n)/hz));
      let value=0;
      for(let j=edge(i);j<Math.max(edge(i)+1,edge(i+1));j++) value=Math.max(value,data[j]||0);
      peak=Math.max(value,peak);
      const height=36*value/255;
      if(value)ctx.fillRect(16+i*12,40-height,8,height);
    }
    if(!peak){
      if(++silent>25){last='';hint('Không có tín hiệu phổ âm thanh')}
      return;
    }
    silent=0;
    if(last!=='active'){strip.setAttribute('aria-label','Phổ âm thanh đang hoạt động');last='active'}
  }
  function attach(v){
    stop();video=v;
    try{
      // Keep playback on its original route. The analyser is never connected to output.
      stream=v.captureStream();
      if (!stream.getAudioTracks().length) throw Error('No audio track');
      context=new AudioContext();
      source=context.createMediaStreamSource(stream);
      analyser=context.createAnalyser();
      analyser.fftSize=4096;analyser.smoothingTimeConstant=.73;
      source.connect(analyser);
      data=new Uint8Array(analyser.frequencyBinCount);
      context.resume().catch(()=>{});
      frame=setInterval(draw,50);
    }catch{
      hint('Trình phát không cung cấp tín hiệu phổ âm thanh');
    }
  }
  function check(){
    const v=document.querySelector('#movie_player video.html5-main-video');
    const ready=!!v && location.pathname==='/watch' && v.readyState>0;
    document.documentElement.classList.toggle('nx-compact',ready);
    if(!ready||!spectrum){
      if(video)stop();
      strip.remove();return;
    }
    if(!strip.isConnected)document.body.append(strip);
    if(v!==video||stream?.getAudioTracks()[0]?.readyState==='ended')attach(v);
  }
  function resume(){if(context?.state==='suspended')context.resume().catch(()=>{})}
  document.addEventListener('pointerdown',resume,true);
  const timer=setInterval(check,500);
  check();
  window.__nexorynRelease=()=>{
    clearInterval(timer);stop();strip.remove();style.remove();
    document.documentElement.classList.remove('nx-compact');
    document.removeEventListener('pointerdown',resume,true);
    delete window.__nexorynRelease;
  };
}
