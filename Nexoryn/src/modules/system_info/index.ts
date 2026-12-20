import {invoke} from '@tauri-apps/api/core';
import {createElement, Cpu, HardDrive, MemoryStick, Monitor, CircuitBoard, Laptop, PanelsTopLeft} from 'lucide';
import {$,change} from '../shared/state';
import {icon} from '../shared/icons';
import './style.css';

export const specs=`<section id="specs" hidden aria-label="Thông tin máy tính">
  <div class="specHead" data-drag>
    ${icon('PanelsTopLeft')}<strong>Thông tin máy tính</strong>
    <button id="refreshSpecs" class="tool" title="Làm mới" aria-label="Làm mới">${icon('RefreshCw')}</button>
    <button id="closeSpecs" class="tool" aria-label="Đóng">${icon('X')}</button>
  </div>
  <div id="specBody"></div>
  <div id="specStatus" role="status"></div>
</section>`;

interface Inventory {
  release:string|null;revision:number|null;
  computer:{Model:string;Manufacturer:string}[];
  os:{Caption:string;OSArchitecture:string;BuildNumber:string;TotalVisibleMemorySize:number;FreePhysicalMemory:number}[];
  cpu:{Name:string;NumberOfCores:number;NumberOfLogicalProcessors:number}[];
  ram:{Capacity:number;SMBIOSMemoryType:number;Manufacturer:string;ConfiguredClockSpeed:number}[];
  gpu:{Name:string;DriverVersion:string;CurrentHorizontalResolution:number;CurrentVerticalResolution:number;CurrentRefreshRate:number}[];
  board:{Product:string;Manufacturer:string}[];
  bios:{SMBIOSBIOSVersion:string}[];
  disks:{Model:string;Size:number}[];
  volumes:{DeviceID:string;Size:number;FreeSpace:number;FileSystem:string}[];
}
function node(tag:string,text=''){
  const el=document.createElement(tag);
  el.textContent=text;
  return el;
}
function join(...parts:(string|null|undefined)[]){
  return parts.filter(Boolean).join(' · ');
}
const number=new Intl.NumberFormat('vi-VN',{maximumFractionDigits:1});
const gb=(bytes:number)=>number.format(bytes/2**30)+' GB';
const types:Record<number,string>={24:'DDR3',26:'DDR4',29:'LPDDR3',30:'LPDDR4',34:'DDR5',35:'LPDDR5'};

function render(data:Inventory){
  const fragment=document.createDocumentFragment();
  function group(symbol:typeof Cpu,label:string){
    const row=node('div'),heading=node('div',label),content=node('div');
    heading.prepend(createElement(symbol));
    row.className='specRow';
    row.append(heading,content);
    fragment.append(row);
    return (name:string,detail?:string)=>{
      content.append(node('b',name||'Chưa có thông tin'));
      if(detail)content.append(node('small',detail));
    };
  }
  const pc=data.computer[0],os=data.os[0];
  if(pc)group(Laptop,'Thiết bị')(pc.Model,pc.Manufacturer);
  const build=os?.BuildNumber && 'Build '+os.BuildNumber+(data.revision==null?'':'.'+data.revision);
  group(PanelsTopLeft,'Windows')(os?.Caption,join(data.release,os?.OSArchitecture,build));
  const cpu=group(Cpu,'Vi xử lý');
  for(const c of data.cpu)cpu(c.Name,join(c.NumberOfCores?c.NumberOfCores+' nhân':'',c.NumberOfLogicalProcessors?c.NumberOfLogicalProcessors+' luồng':''));
  const memory=group(MemoryStick,'RAM');
  const capacity=data.ram.reduce((sum,m)=>sum+Number(m.Capacity||0),0);
  const sticks=data.ram.map(m=>join(m.Capacity?gb(m.Capacity):'',types[m.SMBIOSMemoryType],m.ConfiguredClockSpeed?m.ConfiguredClockSpeed+' MT/s':'',m.Manufacturer?.trim()));
  const visible=os?.TotalVisibleMemorySize*1024;
  memory(join(capacity?gb(capacity):'',visible?gb(visible)+' khả dụng cho Windows':''),
    [...new Set(sticks)].map(s=>{
      const count=sticks.filter(x=>x===s).length;
      return count>1?count+' × '+s:s;
    }).join('\n'));
  if(visible&&os.FreePhysicalMemory!=null){
    const free=os.FreePhysicalMemory*1024;
    memory('Đang dùng '+gb(visible-free)+'  ·  Còn trống '+gb(free));
  }
  const graphics=group(Monitor,'Đồ họa');
  for(const g of data.gpu){
    const screen=g.CurrentHorizontalResolution?g.CurrentHorizontalResolution+' × '+g.CurrentVerticalResolution:'';
    graphics(g.Name,join(screen,g.CurrentRefreshRate>1?g.CurrentRefreshRate+' Hz':'',g.DriverVersion&&'Driver '+g.DriverVersion));
  }
  const board=data.board[0],bios=data.bios[0]?.SMBIOSBIOSVersion;
  group(CircuitBoard,'Bo mạch')([board?.Manufacturer,board?.Product].filter(Boolean).join(' '),bios&&'BIOS '+bios);
  const storage=group(HardDrive,'Lưu trữ');
  for(const d of data.disks)storage(join(d.Model,d.Size?gb(d.Size):''));
  const volumes=node('div');
  volumes.className='specVolumes';
  for(const drive of data.volumes){
    if(!drive.Size||drive.FreeSpace==null)continue;
    const card=node('div'),bar=document.createElement('progress');
    bar.max=Number(drive.Size);
    bar.value=drive.Size-drive.FreeSpace;
    bar.setAttribute('aria-label','Đã dùng trên ổ '+drive.DeviceID);
    card.append(node('b',join(drive.DeviceID,drive.FileSystem)),bar,node('small','Trống '+gb(drive.FreeSpace)+' / '+gb(drive.Size)));
    volumes.append(card);
  }
  fragment.append(volumes);
  $('specBody').replaceChildren(fragment);
}

export function initSpecs(){
  const refresh=$<HTMLButtonElement>('refreshSpecs'),status=$('specStatus');
  async function load(force=false){
    refresh.disabled=true;
    status.textContent='Đang đọc thông tin từ Windows…';
    try{
      const data=await invoke<Inventory>('system_info',{refresh:force});
      render(data);
      status.textContent='Cập nhật lúc '+new Date().toLocaleTimeString('vi-VN');
    }catch{
      status.textContent='Chưa đọc được thông tin máy. Bấm làm mới để thử lại.';
    }finally{refresh.disabled=false}
  }
  $('closeSpecs').onclick=()=>change('compact');
  refresh.onclick=()=>load(true);
  void load();
}
