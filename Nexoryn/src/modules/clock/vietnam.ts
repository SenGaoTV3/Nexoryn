import {SolarDate} from '@nghiavuive/lunar_date_vi';

// Calendar observances, independent of the annual schedule of days off.
const solar:Record<string,string>={
  '1/1':'Tết Dương lịch','3/2':'Thành lập Đảng','14/2':'Valentine','27/2':'Thầy thuốc VN',
  '8/3':'Quốc tế Phụ nữ','26/3':'Thành lập Đoàn','30/4':'Thống nhất đất nước',
  '1/5':'Quốc tế Lao động','7/5':'Điện Biên Phủ','19/5':'Sinh nhật Bác',
  '1/6':'Quốc tế Thiếu nhi','28/6':'Gia đình VN','27/7':'Thương binh liệt sĩ',
  '19/8':'Cách mạng tháng Tám','2/9':'Quốc khánh','10/10':'Giải phóng Thủ đô',
  '20/10':'Phụ nữ VN','20/11':'Nhà giáo VN','22/12':'Quân đội VN',
  '24/12':'Đêm Noel','25/12':'Giáng sinh',
};
const lunar:Record<string,string>={
  '1/1':'Tết Nguyên đán','2/1':'Mùng 2 Tết','3/1':'Mùng 3 Tết','15/1':'Nguyên tiêu',
  '3/3':'Hàn thực','10/3':'Giỗ Tổ Hùng Vương','15/4':'Phật đản','5/5':'Đoan Ngọ',
  '7/7':'Thất tịch','15/7':'Vu Lan','15/8':'Trung thu','23/12':'Ông Công Ông Táo',
};

export function dayInfo(date:Date){
  const labels:string[]=[];
  const event=solar[date.getDate()+'/'+(date.getMonth()+1)];
  if(event)labels.push(event);
  let moon='';
  const jd=SolarDate.jdn(date);
  if(jd>=SolarDate.FIRST_DAY && jd<=SolarDate.LAST_DAY){
    const l=new SolarDate(date).toLunarDate().get();
    moon=l.day+'/'+l.month+(l.leap_month?'N':'');
    const feast=lunar[l.day+'/'+l.month];
    if(feast&&!l.leap_month)labels.unshift(feast);
    if(l.month===12 && l.day>=29 && jd<SolarDate.LAST_DAY &&
      SolarDate.fromJd(jd+1).toLunarDate().get().month===1)labels.unshift('Giao thừa');
  }
  return {moon,holiday:labels.join(' · ')};
}
