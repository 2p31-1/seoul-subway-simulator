// Train information monitors of the Seoul fleet. The layouts follow photographs
// and cab films of the same or a sister set; docs/seoul-tgis.md lists each train,
// its source and what is only an estimate. No photograph is used as a texture.
// Every page is 512×340. Equipment lamps have no simulated faults behind them.
import type {ChangeoverState} from '../seoul/changeover.ts'
import {formation,type BrakeBlend} from '../seoul/brake-blend.ts'
import {airportCar,metroCar,type TrainSpec} from './fleet.ts'
import {lineFiveCollector} from './line5.ts'
import {path,rect} from './passenger-art.ts'

export {rect}
/** Height of the shared display texture, with a strip for the switch legends. */
export const displayHeight=672
type Ctx=CanvasRenderingContext2D
type Align='center'|'left'|'right'
export interface CabState{
  train:TrainSpec;next:string;destination:string;number:string
  speed:number;limit:number;notch:number;left:number;right:number;stopped:boolean
  now?:number;ato?:boolean;brakes?:BrakeBlend;changeover?:ChangeoverState
}
const white='#f2f5f5',black='#0b0c10'
export const cabTime=(n:number)=>[n/3600,n/60%60,n%60].map((v,i)=>String(Math.floor(v)%(i?60:24)).padStart(2,'0')).join(':')
export const handle=(n:number)=>n===-9?'EB':n<0?'B'+(-n):n>0?'P'+n:'N'

export function text(p:Ctx,s:string,x:number,y:number,size:number,c=white,max=300,align:Align='center',weight=600){
  p.font=weight+' '+size+'px "Korail","Apple SD Gothic Neo","Malgun Gothic","Noto Sans KR",sans-serif'
  p.textAlign=align;p.textBaseline='middle';p.fillStyle=c;p.fillText(s,x,y,max)
}
export function box(p:Ctx,x:number,y:number,w:number,h:number,line:string,fill:string,t=1){
  rect(p,x,y,w,h,line)
  rect(p,x+t,y+t,w-2*t,h-2*t,fill)
}
function cell(p:Ctx,x:number,y:number,w:number,h:number,s:string,fill:string,c:string,size:number){
  rect(p,x,y,w,h,fill)
  text(p,s,x+w/2,y+h/2+1,size,c,w-2)
}
function framed(p:Ctx,x:number,y:number,w:number,h:number,s:string,line:string,fill:string,c:string,size:number){
  box(p,x,y,w,h,line,fill)
  text(p,s,x+w/2,y+h/2+1,size,c,w-4)
}
export function dot(p:Ctx,x:number,y:number,r:number,c:string){
  p.fillStyle=c;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
}
export function ring(p:Ctx,x:number,y:number,r:number,c:string,width:number,a=0,b=Math.PI*2){
  p.strokeStyle=c;p.lineWidth=width;p.beginPath();p.arc(x,y,r,a,b);p.stroke()
}
export function line(p:Ctx,c:string,width:number,...xy:number[]){
  p.strokeStyle=c;p.lineWidth=width;p.beginPath()
  for(let i=0;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.stroke()
}
const diamond=(p:Ctx,x:number,y:number,r:number,c:string)=>path(p,c,x-r,y,x,y-r,x+r,y,x,y+r)

// ---- What the pages say about the train ----

/** Percentages of the handle position. Eight brake steps, five of power. */
export const powering=(n:number)=>n>0?Math.round(n/5*100):0
export const braking=(n:number)=>n<0?Math.min(100,Math.round(-n/8*100)):0
const opened=(v:number)=>v>.01
const kPa=(v:number)=>String(Math.round(v))
/** Position digits in the order of the consist. */
export function carDigits(f:TrainSpec):string[]{
  const n=f.count,full=carNumbers(f)
  return Array.from({length:n},(_,i)=>{
    if(full)return full[i][1]
    if(f.code==='KeX')return String(i+1)
    if(/^K[abg]$/.test(f.code))return String(i?n-i:0)
    return String(i===n-1&&/^K[1cdfhi]$/.test(f.code)?9:i)
  })
}
/** Four-digit numbers of the metropolitan sets, seen from the leading cab. */
export function carNumbers(f:TrainSpec):string[]|undefined{
  const last=f.count-1
  if(!/^K[2-9e]$/.test(f.code))return
  return Array.from({length:f.count},(_,i)=>f.code==='Ke'?airportCar(f.number,i):metroCar(f,i)??
    f.number[0]+(f.number[1]==='0'?i:last-i)+f.number.slice(2))
}
const motors=(f:TrainSpec)=>Array.from(formation(f),c=>c==='M')
const collector=(f:TrainSpec,i:number)=>f.wire>0&&(f.code==='K5'?lineFiveCollector(f.number,i):i%3===1&&i<f.count-1)
/** Auxiliary converters and compressors stand on the ends, and in the middle of ten cars. */
const auxiliary=(n:number,i:number)=>i===0||i===n-1||n===10&&i===5
/** Traction is cut in a dead section, and until the supply is selected again. */
const unpowered=(s:CabState)=>!!s.changeover&&(s.changeover.neutral||s.changeover.tractionBlocked)
/** The real page only says "정상" here. While a brake acts the same cell gives
 * the electric share of a motor car, or the cylinder pressure in kPa. */
const inverter=(s:CabState,i:number)=>{
  const regen=s.brakes?.cars[i]?.regen??0
  return unpowered(s)?'OFF':regen>0?Math.max(1,Math.round(regen*100))+'%':'정상'
}
const cylinder=(s:CabState,i:number)=>{
  const bc=s.brakes?.cars[i]?.bc??0
  return bc>=.5?kPa(bc):'정상'
}
const signalling=(s:CabState)=>s.changeover?.signal??(s.train.code==='K2'?'ATP':/^K[1cdfhi]$/.test(s.train.code)?'ATS':'ATC')
const clock=(s:CabState)=>s.now===undefined?'':cabTime(s.now)

interface Look{panel:string;line:string;open:string;shut:string;ok:string;ink:string}
function doors(p:Ctx,k:Look,s:CabState,x:number,y:number,dx:number,h:number,side:number,gap=3){
  const n=s.train.doors.length,open=opened(side)
  for(let i=0;i<s.train.count;i++){
    const u=x+i*dx,w=(dx-gap)/n
    rect(p,u,y,dx-gap,h,k.line)
    for(let j=0;j<n;j++)rect(p,u+j*w+1,y+1,w-(j===n-1?2:1),h-2,open?k.open:k.shut)
  }
}
function pantographs(p:Ctx,s:CabState,x:number,y:number,dx:number,c:string,r=4){
  for(let i=0;i<s.train.count;i++)if(collector(s.train,i))for(const d of [-1,1])diamond(p,x+dx*(i+.5)+d*(r+1)-1,y,r,c)
}
function wheels(p:Ctx,s:CabState,x:number,y:number,dx:number,plain:string,motor:string,r=2.5){
  motors(s.train).forEach((on,i)=>{for(const t of [.2,.78])dot(p,x+dx*(i+t),y,r,on?motor:plain)})
}
/** One row of equipment. Cars left out by `shown` stay blank. */
function row(p:Ctx,k:Look,s:CabState,x:number,y:number,dx:number,h:number,size:number,value:(i:number)=>string|undefined){
  for(let i=0;i<s.train.count;i++){
    const v=value(i)
    if(v===undefined)continue
    const w=dx-1.5
    if(v==='OFF')framed(p,x+i*dx,y,w,h,v,k.line,k.panel,white,size)
    else cell(p,x+i*dx,y,w,h,v,k.ok,k.ink,size)
  }
}
/** Auxiliary supply: converters joined by the extension line and its contactors. */
function supply(p:Ctx,k:Look,s:CabState,x:number,y:number,dx:number,h:number,size:number){
  const n=s.train.count,at=Array.from({length:n},(_,i)=>i).filter(i=>auxiliary(n,i))
  for(let j=1;j<at.length;j++){
    const a=x+at[j-1]*dx+dx-2,b=x+at[j]*dx,mid=(a+b)/2
    line(p,white,1,a,y+h/2,b,y+h/2)
    box(p,mid-4,y+1,8,h-2,white,k.panel,1.5)
  }
  row(p,k,s,x,y,dx,h,size,i=>auxiliary(n,i)?'정상':undefined)
}
const compressors=(s:CabState,i:number,rest:string)=>auxiliary(s.train.count,i)?(s.brakes?.cars[i]?.mr??900)<850?'가동':rest:undefined
function legend(p:Ctx,k:Look,x:number,y:number,size:number){
  text(p,'열림',x-24,y,size);box(p,x-10,y-5,8,10,k.line,k.open)
  text(p,'닫힘',x+16,y,size);box(p,x+30,y-5,8,10,k.line,k.shut)
}
function checks(p:Ctx,names:string[],on:boolean[],x:number,y:number,w:number,dy:number,size:number,line=white,panel=black){
  names.forEach((name,i)=>{
    text(p,name,x,y+i*dy,size,white,w-20,'left')
    box(p,x+w-16,y+i*dy-4.5,13,9,line,on[i]?'#ef4b45':panel,1.5)
  })
}
/** Label and value pairs inside a header box. */
function pairs(p:Ctx,rows:[string,string][],x:number,y:number,w:number,dy:number,size:number,label=white,value=white,cut=.42){
  rows.forEach(([a,b],i)=>{
    text(p,a,x,y+i*dy,size,label,w*cut,'left')
    text(p,b,x+w,y+i*dy,size,value,w*(1-cut)-3,'right')
  })
}
const warning=(s:CabState)=>s.changeover?.neutral?'#ffb63e':s.changeover?.tractionBlocked?'#ff6e5c':'#ffda4b'

// ---- Lines 2 to 5: "D001 운전 정보" of the replacement stock ----
// Set 288 (line 2) and set 316 (line 3).
export function metroPage(p:Ctx,s:CabState){
  const k:Look={panel:'#0c1018',line:'#8c9cb4',open:'#79e279',shut:'#46526e',ok:'#79e279',ink:'#12301c'}
  const teal='#6fc6c8',f=s.train,n=f.count
  rect(p,0,0,512,340,k.panel)
  for(const [x,w] of [[3,69],[73,135],[209,164],[374,61]])box(p,x,4,w,52,teal,k.panel,1.5)
  text(p,String(Math.round(s.speed)),37,26,32,white,62)
  text(p,'km/h',56,48,10)
  pairs(p,[['시       간 :',clock(s)],['열차번호 :',s.number],['종 착 역 :',s.destination]],78,14,124,16,11.5)
  pairs(p,[['다 음 역 :',s.next],['운전모드 :',s.ato?'ATO':signalling(s)+' 수동'],
    ['역 행 / 제 동 :','P '+powering(s.notch)+' %   B '+braking(s.notch)+' %']],214,14,154,16,11.5)
  checks(p,['비상','보안','주차','화재'],[s.notch===-9,false,false,false],378,11,56,12.7,10.5)
  box(p,437,4,72,52,'#a9b9dc',k.panel,3)
  text(p,s.stopped?'정차':'운행',473,24,17,'#cfdcf5',62)
  text(p,s.limit?'제한 '+s.limit:'',473,43,12,'#ffda4b',62)
  text(p,'D001',5,62,8.5,white,60,'left');text(p,'운전 정보',5,71,9,white,60,'left')
  const x=112,dx=376/n,cars=carNumbers(f)??carDigits(f)
  pantographs(p,s,x,63,dx,white)
  cars.forEach((name,i)=>{
    const u=x+i*dx,w=dx-2
    if(i===0)path(p,'#f0f2f2',u,86,u,79,u+7,70,u+w,70,u+w,86)
    else if(i===n-1)path(p,'#f0f2f2',u,70,u+w-7,70,u+w,79,u+w,86,u,86)
    else rect(p,u,70,w,16,'#f0f2f2')
    text(p,name,u+w/2,79,12,'#1b2028',w-3)
  })
  wheels(p,s,x,90,dx,white,'#4fce74')
  doors(p,k,s,x,95,dx,21,s.right);doors(p,k,s,x,136,dx,21,s.left)
  const side=(name:string,y:number)=>text(p,name,100,y,11,white,92,'right')
  text(p,'PSD',86,81,11,white,40,'right');box(p,90,75,6,12,k.line,k.shut);diamond(p,x-8,81,3.5,'#ffd838')
  side('우측',106);side('출입문',126);side('좌측',147);side('ADBS',166)
  legend(p,k,293,166,11)
  line(p,'#d8d2bf',2,48,82,27,82,27,166,68,166)
  line(p,'#d8d2bf',2,48,181,33,181,33,294,48,294)
  const y=(i:number)=>175+15.6*i,h=14
  ;['ATP/ATO','V V V F','제동장치','S I V','H V A C','주공기압축기','화재경보','객실인터폰'].forEach((name,i)=>side(name,y(i)+h/2+1))
  const motor=motors(f)
  row(p,k,s,x,y(0),dx,h,10.5,i=>i===0?'정상':undefined)
  rect(p,x+(n-1)*dx,y(0),dx-1.5,h,'#a9b4e0')
  row(p,k,s,x,y(1),dx,h,10.5,i=>motor[i]?inverter(s,i):undefined)
  row(p,k,s,x,y(2),dx,h,10.5,i=>cylinder(s,i))
  supply(p,k,s,x,y(3),dx,h,10.5)
  row(p,k,s,x,y(4),dx,h,10.5,()=>'25')
  text(p,'℃',500,y(4)+h/2,10)
  row(p,{...k,ok:'#a9b4e0'},s,x,y(5),dx,h,10.5,i=>compressors(s,i,'정지'))
  row(p,k,s,x,y(6),dx,h,10.5,()=>'정상');row(p,k,s,x,y(7),dx,h,10.5,()=>'정상')
  rect(p,14,302,484,7,'#e8e3da')
  ;[[16,'고장정보'],[83,'상태정보'],[150,'출고전검사'],[362,'고압/제동'],[431,'서비스기기']].forEach(([u,name])=>
    framed(p,u as number,313,66,24,name as string,'#8fd3c0','#23796c',white,12.5))
  if(s.changeover?.notice)cell(p,220,313,138,24,s.changeover.notice,warning(s),black,12.5)
}

// ---- Line 9 and the airport line: "D001 운전일반" ----
export function generalPage(p:Ctx,s:CabState,airport=false){
  const k:Look={panel:airport?'#1b1c1e':'#08090d',line:'#e6eaea',open:airport?'#8fc93a':'#3fe06a',shut:airport?'#1b1c1e':'#08090d',
    ok:airport?'#8fc93a':'#3fdc62',ink:'#11331c'}
  const cyan='#53b9c4',f=s.train,n=f.count,blue=airport?'#3b62b8':'#1d5fe6'
  rect(p,0,0,512,340,k.panel)
  for(const [x,w] of [[0,80],[80,102],[182,117],[299,93],[392,51],[443,69]])box(p,x,1,w,46,cyan,k.panel)
  rect(p,1,2,78,44,s.ato||!airport?blue:k.panel)
  text(p,s.ato?'자동':'수동',40,25,25,airport?white:'#f8e58a',72)
  framed(p,0,47,80,20,airport?'주 ATC':'ATC 2',cyan,k.panel,white,12)
  pairs(p,[['시각:',clock(s)],['열차번호:',s.number],['차량번호:',f.number]],84,11,94,13.5,11.5,white,airport?'#f4ee57':white)
  pairs(p,[['출입문:','수동/수동'],['종착역:',s.destination],['다음역:',s.next]],186,11,109,13.5,11.5)
  pairs(p,[['역행:',powering(s.notch)+' %'],['제동:',braking(s.notch)+' %'],['목표속도:',(s.limit||'-')+' km']],303,11,86,13.5,11.5,white,white,.55)
  checks(p,['비상','보안','주차'],[s.notch===-9,false,false],396,11,47,13.5,11)
  checks(p,['강제완해','연장급전','승객경보'],[false,false,false],447,11,65,13.5,11)
  framed(p,443,47,69,20,Math.round(s.speed)+' km/h',cyan,k.panel,white,12)
  text(p,'D001 운전일반',83,55,10.5,white,110,'left')
  const x=airport?130:150,dx=(airport?270:252)/n
  path(p,'#f0dc3e',x-20,79,x-7,71,x-7,87)
  pantographs(p,s,x,64,dx,white)
  const names=carDigits(f)
  p.fillStyle='#f0f3f3';p.beginPath();p.roundRect(x,70,n*dx,18,[9,9,0,0]);p.fill()
  names.forEach((name,i)=>{
    if(i)line(p,'#1c1e22',1,x+i*dx,70,x+i*dx,88)
    text(p,name,x+(i+.5)*dx,80,14,'#16181c',dx-3)
  })
  wheels(p,s,x,91,dx,white,k.ok)
  doors(p,k,s,x,96,dx,19,s.left,2);doors(p,k,s,x,125,dx,19,s.right,2)
  const right=x+n*dx+20
  text(p,'좌측',right,106,12);text(p,'우측',right,135,12)
  text(p,'출입문(      )',x-54,121,12,white,90);text(p,'BS',x-39,121,12,'#e8403c')
  legend(p,k,x+n*dx/2-6,153,11)
  const names2=airport?['ADBS','ATO','C / I','제동장치','보조전원장치','공기압축기','승객경보','화재경보']:
    ['ADBS','P S D','A T O','V V V F','제동장치','보조전원장치','공기압축기','화재경보']
  const y=(i:number)=>163+(i-1)*(airport?16.5:17.5),h=airport?14:15
  names2.forEach((name,i)=>text(p,name,x-14,i?y(i)+h/2+1:153,11.5,white,110,'right'))
  const at=(name:string)=>y(names2.indexOf(name)),motor=motors(f)
  if(!airport)for(let i=0;i<n;i++)box(p,x+i*dx,at('P S D')+3,dx-2,9,white,s.stopped&&(opened(s.left)||opened(s.right))?k.open:k.panel)
  row(p,k,s,x,at(airport?'ATO':'A T O'),dx,h,11,i=>i===0?s.ato?'정상':'OFF':i===n-1?'정상':undefined)
  row(p,k,s,x,at(airport?'C / I':'V V V F'),dx,h,11,i=>motor[i]?inverter(s,i):undefined)
  row(p,k,s,x,at('제동장치'),dx,h,11,i=>cylinder(s,i))
  supply(p,k,s,x,at('보조전원장치'),dx,h,11)
  row(p,k,s,x,at('공기압축기'),dx,h,11,i=>compressors(s,i,'OFF')??(airport?undefined:'OFF'))
  if(airport)for(let i=0;i<n;i++)box(p,x+i*dx,at('승객경보'),dx-2,h,'#7e8588',k.panel)
  row(p,k,s,x,at('화재경보'),dx,h,11,()=>'정상')
  if(airport)cell(p,0,281,512,20,(s.stopped?'정차역  ':'다음역  ')+s.next,'#a4c93a','#20260f',14)
  else line(p,white,1.5,4,298,508,298)
  ;[[0,'고장정보'],[70,'상태정보'],[140,'출고전검사'],[210,'검수모드'],[372,'고압/제동'],[442,'서비스기기']].forEach(([u,name])=>
    framed(p,u as number,airport?303:308,69,airport?35:28,name as string,'#9fbcf0',blue,white,12.5))
}

// ---- Lines 6 and 7: the colour panel of the first SMRT stock. Line 8 keeps
// the older amber one with the same arrangement. ----
export function rapidPage(p:Ctx,s:CabState){
  const k:Look={panel:'#17131f',line:'#e9ecf0',open:'#4fe57a',shut:'#17131f',ok:'#56e07c',ink:'#0f3a1d'}
  const blue='#3d5fd0',f=s.train,n=f.count
  rect(p,0,0,512,340,k.panel)
  line(p,white,1.5,3,2,3,58,78,58,78,2);line(p,white,1.5,3,42,78,42)
  text(p,s.ato?'A':'M',40,22,33,'#f3e34d',60);text(p,'주 ATC',40,51,11,'#f3e34d',60)
  rect(p,80,2,108,42,blue);rect(p,190,2,104,42,blue);rect(p,330,2,108,42,blue)
  pairs(p,[['시각:',clock(s)],['다음역:',s.next],['종착역:',s.destination]],84,9,100,13,11.5)
  pairs(p,[['역행:',powering(s.notch).toFixed(2)+'%'],['제동:',braking(s.notch).toFixed(2)+'%'],['주간제어:',handle(s.notch)]],194,9,96,13,11.5)
  ;['비상','보안','주차'].forEach((name,i)=>framed(p,296,2+i*14,32,13,name,white,i===0&&s.notch===-9?'#e8453f':blue,white,10))
  pairs(p,[['속도:',Math.round(s.speed)+' km/h'],['ATC 코드:',s.limit?String(s.limit):'-'],['열차번호:',s.number]],334,9,100,13,11.5,white,white,.5)
  line(p,white,1.5,440,46,508,46,508,2)
  text(p,'차량: '+f.number,472,56,11,'#f3e34d',72)
  text(p,'D001',84,54,9.5,white,40,'left');text(p,'일반 화면',134,54,12.5)
  const x=116,dx=304/n
  diamond(p,x-12,79,6,white)
  pantographs(p,s,x,64,dx,white,5)
  p.fillStyle='#f4f6f6';p.beginPath();p.roundRect(x,70,n*dx-3,17,[9,9,0,0]);p.fill()
  carDigits(f).forEach((name,i)=>text(p,name,x+(i+.5)*dx-1,79,13,'#1b1a24',dx-6))
  wheels(p,s,x,89,dx,'#17131f','#3aa860',2)
  doors(p,k,s,x,94,dx,20,s.right,4);doors(p,k,s,x,126,dx,20,s.left,4)
  const left=(name:string,y:number)=>text(p,name,8,y,11.5,white,94,'left')
  left('출입문',98);text(p,'(오른쪽)',84,105,11);left('DSBS',116);text(p,'(왼쪽)',84,137,11)
  ring(p,26,132,5.5,white,1.5)
  legend(p,k,x+n*dx/2,156,11)
  ;['ATO','TWC','VVVF (SM)','제동장치','보조 전원장치','공기압축기','승객 경보'].forEach((name,i)=>left(name,170+18.6*i))
  const h=15.5,at=(i:number)=>162+18.6*i,motor=motors(f),off=(i:number)=>row(p,k,s,x,at(i),dx,h,10.5,j=>j===n-1?'OFF':undefined)
  row(p,s.ato?k:{...k,ok:'#efd95a'},s,x,at(0),dx,h,10.5,i=>i===0?s.ato?'정상':'수동':undefined);off(0)
  row(p,k,s,x,at(1),dx,h,10.5,i=>i===0?'정상':undefined);off(1)
  row(p,k,s,x,at(2),dx,h,10.5,i=>motor[i]?inverter(s,i):undefined)
  row(p,k,s,x,at(3),dx,h,10.5,i=>cylinder(s,i))
  supply(p,k,s,x,at(4),dx,h,10.5)
  row(p,k,s,x,at(5),dx,h,10.5,i=>compressors(s,i,'OFF'))
  row(p,k,s,x,at(6),dx,h,10.5,()=>'OFF')
  cell(p,434,106,74,27,s.stopped?'정차':'운행','#56e07c','#123c1d',15)
  framed(p,434,134,74,27,'고압 정보','#9db0f0',blue,white,12);framed(p,434,162,74,27,'제동 정보','#9db0f0',blue,white,12)
  line(p,white,1.5,4,297,508,297)
  ;[[116,'검수 메뉴'],[199,'출고전 시험'],[282,'상태확인'],[402,'로그 오프']].forEach(([u,name])=>
    framed(p,u as number,304,82,31,name as string,'#c3cff7',blue,white,13))
}
export function amberPage(p:Ctx,s:CabState){
  const back='#26262c',amber='#f2c62e',dim='#d9c98c',f=s.train,n=f.count
  const k:Look={panel:back,line:dim,open:amber,shut:back,ok:amber,ink:'#3b2f0a'}
  rect(p,0,0,512,340,back)
  line(p,dim,1.3,84,2,84,72,2,72);line(p,dim,1.3,2,56,84,56);line(p,dim,1.3,84,52,430,52)
  line(p,dim,1.3,430,2,430,60,510,60)
  text(p,s.ato?'A':'M',42,30,36,dim,60);text(p,'주 ATC',42,65,11.5,amber,70)
  pairs(p,[['시각:',clock(s)],['다음역:',s.next],['종착역:',s.destination]],92,12,152,14,13,amber,dim)
  pairs(p,[['요구량:',s.notch?handle(s.notch):'-'],['ATC 코드:',s.limit?String(s.limit):'-'],['열차번호:',s.number]],268,12,152,14,13,amber,dim)
  text(p,s.notch===-9?'비상제동':'',470,31,15,amber,74)
  text(p,'D001',102,62,10.5,dim);text(p,'일반 화면',150,62,13,amber)
  const x=106,dx=330/n,y=82
  path(p,amber,x-22,y+8,x-14,y+2,x-14,y+6,x-7,y+6,x-7,y+10,x-14,y+10,x-14,y+14)
  line(p,dim,1.3,x,y+17,x+9,y,x+n*dx-9,y,x+n*dx,y+17,x,y+17)
  pantographs(p,s,x,y-7,dx,amber,6)
  carDigits(f).forEach((name,i)=>{
    if(i)line(p,dim,1.3,x+i*dx,y,x+i*dx,y+17)
    text(p,name,x+(i+.5)*dx,y+9,12,dim)
  })
  motors(f).forEach((on,i)=>{for(const t of [.16,.84])on?dot(p,x+dx*(i+t),y+20,2.4,amber):ring(p,x+dx*(i+t),y+20,2.2,dim,1)})
  const u=(i:number)=>x+(i+.5)*dx-16
  for(const [row,side] of [s.right,s.left].entries())for(let i=0;i<n;i++){
    const a=u(i),b=107+row*22
    box(p,a,b,33,17,dim,opened(side)?amber:back,1.3)
    if(!opened(side))for(let j=1;j<4;j++)line(p,dim,1.3,a+j*8.2,b,a+j*8.2,b+17)
  }
  text(p,'객실출입문',8,115,13,amber,80,'left');text(p,'(DSBS)',22,133,12,dim,70,'left')
  box(p,451,95,7,14,dim,amber);text(p,': 열림',482,103,12,amber);box(p,451,114,7,14,dim,back);text(p,': 닫힘',482,122,12,amber)
  ;['ATO','TWC','VVVF','제동장치','SIV','COMP  MAIN'].forEach((name,i)=>text(p,name,8,163+20*i,i===3?13:12,i===3?amber:dim,88,'left'))
  const mark=(i:number,j:number,value:string)=>value==='OFF'?framed(p,u(i),155+20*j,33,15,value,dim,back,dim,10.5):
    cell(p,u(i),155+20*j,33,16,value==='정상'?'':value,amber,k.ink,12)
  const motor=motors(f)
  mark(0,0,s.ato?'정상':'OFF');mark(0,1,'정상');mark(n-1,0,'OFF');mark(n-1,1,'OFF')
  for(let i=0;i<n;i++){
    if(motor[i])mark(i,2,inverter(s,i))
    mark(i,3,cylinder(s,i))
    if(auxiliary(n,i)){mark(i,4,'정상');mark(i,5,compressors(s,i,'OFF')==='OFF'?'OFF':'정상')}
  }
  const mid=x+n*dx/2
  line(p,dim,1.3,u(0)+34,243,mid-5,243);line(p,dim,1.3,mid+5,243,u(n-1)-1,243)
  line(p,dim,1.3,mid-5,238,mid-5,248);line(p,dim,1.3,mid+5,238,mid+5,248)
  line(p,dim,1.3,4,282,508,282)
  ;[[104,'유지보수','메뉴'],[176,'출고전','시험'],[248,'상태','확인'],[392,'로그','오프']].forEach(([a,b,c])=>{
    box(p,a as number,289,66,46,'#f5dc2f',back,3)
    text(p,b as string,a as number+33,303,13,dim,58);text(p,c as string,a as number+33,320,13,dim,58)
  })
}

// ---- KORAIL ----
const voltage=(s:CabState)=>!s.changeover||s.changeover.power==='AC'?['AC',s.changeover?.neutral?'0':'25']:['DC',s.changeover.neutral?'0':'1.5']
/** "운전상태" of 331910 on the Gyeongui line and of the trainers for VVVF sets. */
export function korailPage(p:Ctx,s:CabState){
  const back='#15161b',blue='#2f8fe0',pink='#f2a6dc',grey='#d8d3cc',f=s.train,n=f.count,[kind,volts]=voltage(s)
  rect(p,0,0,512,340,back)
  rect(p,0,0,512,28,'#1f9be8');path(p,'#4fb2f2',90,0,120,0,104,28,74,28);path(p,'#4fb2f2',390,0,420,0,404,28,374,28)
  text(p,'운전상태',42,15,16,white,76);text(p,s.stopped?s.next+' 정차':s.next+' 방면',240,15,16,white,250);text(p,clock(s),460,15,17,white,96)
  text(p,kind+'  '+volts+' KV',50,42,15,grey,92);text(p,f.number,50,60,15,'#d9c98a',92)
  text(p,'출 입 문',50,83,20,grey,92);text(p,'차량별 동작',50,106,16,grey,92)
  const x=112,dx=304/n,motor=motors(f)
  carDigits(f).forEach((name,i)=>{
    const u=x+i*dx,a=i===0?6:0,b=i===n-1?6:0
    path(p,grey,u,66,u,48+a,u+a,48,u+dx-2-b,48,u+dx-2,48+b,u+dx-2,66)
    rect(p,u+3,51,dx-8,12,back);text(p,name,u+dx/2-1,58,13,grey,dx-8)
    if(collector(f,i))for(const d of [-1,1])path(p,white,u+dx/2+d*6-5,46,u+dx/2+d*6+3,46,u+dx/2+d*6-1,38)
    const open=opened(s.left)||opened(s.right)
    box(p,u,71,dx-3,opened(s.left)?14:15,pink,opened(s.left)?back:pink,1.5)
    box(p,u,86,dx-3,15,pink,opened(s.right)?back:pink,1.5)
    if(open){
      if(opened(s.left))text(p,'열림',u+dx/2-1,79,11,pink,dx-6)
      if(opened(s.right))text(p,'열림',u+dx/2-1,94,11,pink,dx-6)
    }
    if(!motor[i])return
    // Filled while the motor car draws or returns power.
    const on=!unpowered(s)&&(s.notch>0||(s.brakes?.cars[i]?.regen??0)>0)
    if(on)dot(p,u+dx/2-1,118,10,pink)
    ring(p,u+dx/2-1,118,10,on?pink:white,3)
  })
  // The page for brake tests lists cylinder pressure by car. Show that row only while air acts.
  if(s.brakes?.cars.some(c=>c.bc>=.5)){
    text(p,'BC압력(kPa)',50,145,14,grey,96)
    s.brakes.cars.forEach((c,i)=>text(p,kPa(c.bc),x+i*dx+dx/2-1,145,15,white,dx-3))
  }
  ;['모 터','PWM','VVVF','SIV'].forEach((name,i)=>framed(p,430,40+i*29,78,28,name,'#d6ecff',blue,white,17))
  const y=168
  box(p,4,y-8,84,18,grey,back,1.5);text(p,'속도 / 제어',46,y+2,13,grey,78)
  box(p,4,y+12,504,84,grey,back,1.5);line(p,grey,1.5,4,y+54,508,y+54)
  framed(p,5,y+13,84,41,'속 도',grey,blue,white,18);framed(p,5,y+55,84,40,'NOTCH',grey,blue,white,18)
  text(p,Math.round(s.speed)+' ㎞',226,y+34,25,white,126,'right')
  text(p,s.notch===-9?'EB':s.notch?(s.notch>0?'P':'B')+Math.abs(s.notch)+'.0':'OFF',190,y+76,24,s.notch===-9?'#ff5c4d':white,100,'right')
  framed(p,232,y+13,84,41,signalling(s),grey,blue,white,18);framed(p,232,y+55,84,40,'열차번호',grey,blue,white,17)
  text(p,s.limit?String(s.limit):'Y',330,y+34,22,'#ffe07a',60,'left');text(p,s.number,330,y+76,19,white,84,'left')
  text(p,'행선 '+s.destination,502,y+70,14,white,88,'right');text(p,clock(s),502,y+86,14,white,88,'right')
  if(s.changeover?.notice)cell(p,4,268,504,24,s.changeover.notice,warning(s),black,16)
  else if(s.notch===-9){
    cell(p,4,268,100,24,'비상제동','#c4342e',white,15);cell(p,108,268,86,24,'체 결','#c4342e',white,15)
  }
  ;['운전','차량','고장','시험','','제동','기기','서비스'].forEach((name,i)=>framed(p,i*64,298,63,38,name,'#cfe6ff',name?'#3f86d8':'#f2f2f2',white,16))
}
/** "312x16" when new, and a sister set whose emergency notice was open. */
export function korailNewPage(p:Ctx,s:CabState){
  const back='#33373d',teal='#7aa9a6',green='#86e04c',f=s.train,n=f.count,[kind,volts]=voltage(s),emergency=s.notch===-9
  const k:Look={panel:back,line:'#b9c0c4',open:'#ffe23c',shut:'#e59bea',ok:green,ink:'#17310e'}
  rect(p,0,0,512,340,back)
  text(p,clock(s),6,12,15,white,130,'left')
  box(p,3,22,136,19,teal,back);text(p,'가선전압',8,32,12.5,white,60,'left');text(p,kind+'  '+volts+' kV',134,32,13,white,70,'right')
  box(p,3,42,136,19,teal,back);text(p,'다음역',8,52,12.5,white,60,'left');text(p,s.next,134,52,13,white,84,'right')
  text(p,'차량번호',8,72,12,white,60,'left');text(p,f.number,64,72,12.5,white,70,'left')
  for(const [x,w] of [[140,62],[202,62],[264,96]])box(p,x,3,w,58,teal,back)
  text(p,signalling(s),171,13,11.5,'#d8d2c4',56)
  cell(p,143,21,56,37,s.limit?String(s.limit):'-','#f2e64a','#26240c',25)
  text(p,emergency?'EB':handle(s.notch),233,33,28,'#efeadd',56)
  text(p,String(Math.round(s.speed)),306,30,34,white,70);text(p,'km/h',341,52,11)
  const state=emergency?'비상':s.notch<0?'제동':s.notch>0?'역행':'타행'
  cell(p,361,3,58,58,state,emergency?'#f2553f':s.notch<0?'#e8a63a':s.notch>0?'#3f9e55':'#59626a',white,20)
  cell(p,420,3,89,17,s.ato?'자동운전':'수동운전',green,'#1f3a10',12)
  text(p,s.stopped?'정차 중':'운행 중',464,41,15,white,84);line(p,teal,1,3,83,509,83)
  const x=100,dx=372/n
  pantographs(p,s,x,88,dx,white)
  p.fillStyle='#efeec4';p.beginPath();p.roundRect(x,94,n*dx,20,[9,9,2,2]);p.fill()
  p.fillStyle='#a6ee62';p.beginPath();p.roundRect(x,94,dx,20,[9,0,0,2]);p.fill()
  carDigits(f).forEach((name,i)=>{
    if(i)line(p,'#9c9c84',1,x+i*dx,94,x+i*dx,114)
    text(p,name,x+(i+.5)*dx,103,13,'#33352a',dx-4)
    rect(p,x+i*dx+dx*.2,110,dx*.6,4,'#3f4148')
  })
  doors(p,k,s,x,119,dx,19,s.left,1);doors(p,k,s,x,139,dx,19,s.right,1)
  text(p,'출입문',50,125,14,white,86);cell(p,10,136,80,20,opened(s.left)||opened(s.right)?'열림':'닫힘','#5fb3e8','#fff27a',15)
  text(p,'좌',485,129,12);text(p,'우',485,149,12)
  const side=(name:string,y:number)=>text(p,name,94,y,13.5,white,86,'right')
  side('추진장치',181);side('제동장치',206);side('보조전원',231)
  motors(f).forEach((on,i)=>{
    if(!on)return
    const live=!unpowered(s)&&(s.notch>0||(s.brakes?.cars[i]?.regen??0)>0)
    if(live)dot(p,x+(i+.5)*dx,181,9,green)
    ring(p,x+(i+.5)*dx,181,9,live?green:white,2)
  })
  row(p,k,s,x,198,dx,16,12,i=>cylinder(s,i)==='정상'?'':cylinder(s,i))
  line(p,'#aab0b6',1.5,x+dx/2,231,x+(n-.5)*dx,231)
  for(let i=0;i<n;i++)if(auxiliary(n,i))cell(p,x+i*dx+1,223,dx-3,16,'SIV','#5a93dc',white,11.5)
  line(p,teal,1,3,247,509,247)
  text(p,'열차번호',8,259,13,white,60,'left');text(p,s.number,72,259,14,white,90,'left')
  text(p,'행선지',300,259,13,white,60);text(p,s.destination,334,259,14,white,170,'left')
  const notice=s.changeover?.notice
  cell(p,3,271,506,20,notice||(s.stopped?'정차역 ':'다음역 ')+s.next,notice?warning(s):'#7fd63e','#1d300f',14)
  ;['고장정보','상태정보','출고검사','기기정보','차상신호','비상조치','냉난방','서비스'].forEach((name,i)=>
    framed(p,2+i*63.6,293,63,44,name,'#c4d8f4','#4378c4',white,13.5))
  if(!emergency)return
  box(p,96,112,300,126,'#ffb9a5','#f2664c',2)
  text(p,'비상제동 체결',246,152,25,white,270)
  framed(p,208,192,76,30,'확인',white,'#4c4f58',white,15)
}

// ---- Rotem monitors with an outlined consist: Shinbundang, Incheon 2 ----
/** "운전일반" of the D000 series. The three light metros have no published
 * page and take this one, as an estimate. */
export function capsulePage(p:Ctx,s:CabState){
  const back='#1f2430',cyan='#2aa6cf',blue='#2a5cb8',f=s.train,n=f.count,name=carNumbers(f),digits=carDigits(f)
  rect(p,0,0,512,340,back)
  cell(p,2,2,42,24,'운전','#c9342e',white,14);cell(p,2,27,42,20,s.ato?'자동':'수동',cyan,white,13)
  text(p,'열차번호',50,15,12,white,54,'left');text(p,s.number,106,15,14,'#62e06a',70,'left')
  text(p,'운전일반',256,14,20,white,110);text(p,clock(s),506,14,18,white,110,'right')
  cell(p,46,29,34,18,'보안','#4a5263',white,12);cell(p,82,29,34,18,'비상',s.notch===-9?'#e8352f':'#4a5263',white,12)
  text(p,'출입문',142,33,10.5);text(p,opened(s.left)||opened(s.right)?'열림':'닫힘',142,45,11,'#62e06a')
  text(p,'다음역',194,38,12,white,40);text(p,s.next,217,38,14,'#62e06a',84,'left')
  text(p,'속도',318,33,11);text(p,'km/h',318,45,10);text(p,String(Math.round(s.speed)),366,39,22,'#3fc0f0',46,'right')
  cell(p,376,29,52,18,'제한속도','#c9342e',white,11.5);text(p,s.limit?String(s.limit):'-',504,39,21,'#ff5a4f',60,'right')
  const x=74,dx=404/n,height=n<4?40:34,y=66
  p.strokeStyle=white;p.lineWidth=2.5;p.beginPath();p.roundRect(x-26,y,n*dx+52,height,[24,24,6,6]);p.stroke()
  path(p,'#e8ecec',x-42,y+18,x-32,y+10,x-32,y+26)
  const role=(i:number)=>i===0?'Tc1':i===n-1?n<4?'Mc2':'Tc2':motors(f)[i]?i%2?'M1':'M2':'T'
  for(let i=0;i<n;i++){
    const u=x+i*dx
    text(p,n<4?i?'Mc2':'Mc1':role(i),u+dx/2,58,11.5)
    box(p,u+2,y+4,dx-4,height-8,'#c9d6e4',back,1.5)
    for(let j=0;j<f.doors.length;j++){
      const w=(dx-10)/f.doors.length,a=u+5+j*w
      rect(p,a,y+3,w-3,6,opened(s.left)?'#ffd23a':cyan);rect(p,a,y+height-9,w-3,6,opened(s.right)?'#ffd23a':cyan)
    }
    text(p,name?.[i]??f.number[0]+digits[i]+f.number.slice(2),u+dx/2,y+height/2+1,15,white,dx-8)
    if(collector(f,i))line(p,'#ff5a4f',2.5,u+dx*.62,y-9,u+dx*.62+7,y-5,u+dx*.62,y-1)
  }
  text(p,'출입문',6,113,12,white,60,'left');cell(p,4,122,62,24,'운전상태',blue,white,13)
  const label=(name:string,y:number,c=white)=>text(p,name,6,y,12,c,62,'left')
  label('추진명령',160);text(p,powering(s.notch)+' %',62,176,16,white,54,'right')
  label('제동명령',196);text(p,braking(s.notch)+' %',62,212,16,s.notch<0?'#ff7ce8':white,54,'right')
  label('신호장치',231);label('보조전원',248);label('공기압축기',265);label('H V A C',282)
  motors(f).forEach((motor,i)=>{
    const u=x+i*dx+dx*.18,w=dx*.64
    if(motor){
      const regen=s.brakes?.cars[i]?.regen??0,power=unpowered(s)?0:s.notch>0?powering(s.notch):-Math.round(regen*100)
      cell(p,u,130,w,16,'HSCB',cyan,white,12);cell(p,u,147,w,16,'INV',cyan,white,12);cell(p,u,164,w,17,power+'%',cyan,white,13)
    }
    // Brake cylinder pressure in bar, as on the real page.
    cell(p,u,190,w,17,((s.brakes?.cars[i]?.bc??0)/100).toFixed(1),cyan,white,14)
    if(i===0||i===n-1)cell(p,u,224,w,15,'VOBC',i?cyan:'#dff3fa',i?white:back,12)
    if(auxiliary(n,i))cell(p,u,241,w,15,'SIV',cyan,white,12)
    if(auxiliary(n,i))framed(p,u,258,w,14,compressors(s,i,'정지')??'','#6b788e',back,white,11)
    cell(p,u,275,w,15,'24',cyan,white,12)
  })
  text(p,'정상',400,214,10);rect(p,412,210,9,8,cyan);text(p,'불량',438,214,10);rect(p,450,210,9,8,'#e8352f')
  rect(p,0,294,512,17,'#1c5f74');text(p,'메시지:  '+(s.stopped?s.next+' 정차':s.next+' 방면'),6,303,13,'#ffd98a',480,'left')
  ;[[2,'고장정보'],[76,'상태정보'],[150,'서비스기기'],[338,'검수정보'],[412,'도움말']].forEach(([u,name])=>
    framed(p,u as number,314,u===412?98:72,24,name as string,'#8fb4ee',blue,white,13))
}
/** Incheon 2, "운전" page with a column of equipment under each car. */
export function pairPage(p:Ctx,s:CabState){
  const back='#17181c',cyan='#2f9fd8',f=s.train,n=f.count,digits=carDigits(f),open=opened(s.left)||opened(s.right)
  rect(p,0,0,512,340,back)
  cell(p,2,2,54,30,'운전','#e8edf4','#26499c',18);cell(p,2,33,54,17,s.ato?'자동':'수동','#8fc3ea','#10233c',12)
  text(p,'운 전 화 면',212,15,20,white,190);text(p,clock(s),506,15,19,white,120,'right')
  rect(p,58,33,452,17,'#5a4f58')
  text(p,s.number,96,42,13,white,70);cell(p,140,33,60,17,open?'열림':'닫힘',open?'#ffd23a':'#77b52e','#14240a',12)
  text(p,Math.round(s.speed)+' km/h',244,42,15,'#c8f03e',80)
  cell(p,290,33,74,17,'DC 750V','#d64a42',white,12);cell(p,366,33,68,17,s.notch===-9?'비상제동':handle(s.notch),'#e2703a',white,12)
  cell(p,436,33,74,17,s.limit?s.limit+' km/h':'-','#d64a42',white,12)
  const x=104,dx=232/n,y=62
  p.strokeStyle='#dfe8f2';p.lineWidth=4;p.beginPath();p.roundRect(x-14,y,n*dx+22,38,18);p.stroke()
  path(p,'#d6e23a',x-38,y+19,x-24,y+10,x-24,y+28)
  for(let i=0;i<n;i++){
    const u=x+i*dx,w=dx-6,car=s.brakes?.cars[i],regen=car?.regen??0
    box(p,u,y+5,w,28,'#dfe8f2','#24324e',1.5);text(p,f.number[0]+digits[i]+f.number.slice(2),u+w/2,y+20,16,white,w-8)
    for(let j=0;j<f.doors.length;j++){
      const v=w/f.doors.length
      rect(p,u+3+j*v,y+6,v-6,5,opened(s.left)?'#ffd23a':cyan);rect(p,u+3+j*v,y+27,v-6,5,opened(s.right)?'#ffd23a':cyan)
    }
    const a=u+w/2-34
    rect(p,a-3,112,74,184,'#0f6f62')
    ;['HSCB','INV 1','INV 2',s.notch>0?powering(s.notch)+' %':-Math.round(regen*100)+' %','VOBC','SIV',((car?.bc??0)/100).toFixed(1),'24'].forEach((v,j)=>
      cell(p,a,114+j*22.7,68,21,v,j%2?'#3fb0e2':cyan,white,13))
  }
  ;['차단기','추진장치','','추진/회생','신호장치','보조전원','제동 (bar)','실내온도'].forEach((name,j)=>text(p,name,8,125+j*22.7,13,j===3||j===6?'#f08be8':white,84,'left'))
  pairs(p,[['다음역',s.next],['종착역',s.destination],['추진명령',powering(s.notch)+' %'],['제동명령',braking(s.notch)+' %'],['MR',kPa(s.brakes?.cars[0]?.mr??900)+' kPa']],
    358,126,146,30,14.5,'#c9d4e2',white)
  rect(p,2,299,508,9,'#f1efe6')
  ;['고장정보','상태정보','냉난방','서비스'].forEach((name,i)=>framed(p,2+i*75,311,73,27,name,'#bcd6f6','#4f83c8',white,14))
  framed(p,420,311,90,27,'검수정보','#bcd6f6','#4f83c8',white,14)
}

// ---- Incheon 1, 1000 series ----
export function incheonPage(p:Ctx,s:CabState){
  const back='#16171a',yellow='#f0d23c',edge='#5fa6dc',green='#58d62e',f=s.train,n=f.count,motor=motors(f)
  const k:Look={panel:back,line:'#cfd6da',open:'#ff5d4c',shut:'#2aa0ae',ok:'#e8eaf6',ink:'#25304e'}
  rect(p,0,0,512,340,back)
  box(p,2,2,60,44,edge,back,2);box(p,62,2,172,44,edge,back,2);box(p,234,2,78,44,edge,back,2);box(p,312,2,198,44,edge,back,2)
  text(p,s.ato?'A':'M',32,25,34,yellow,52)
  pairs(p,[['시  각',clock(s)],['열차번호',s.number],['다 음 역',s.next]],68,11,160,13,12.5,yellow,yellow)
  text(p,'속도',273,12,12,yellow);text(p,Math.round(s.speed)+' km/h',273,31,17,yellow,72)
  pairs(p,[['주간제어',handle(s.notch)],['ATC 속도',s.limit?String(s.limit):'-'],['종 착 역',s.destination]],318,11,134,13,12.5,yellow,yellow)
  cell(p,458,6,24,17,'비상',s.notch===-9?'#ff3b30':'#4a3034',white,10);cell(p,484,6,24,17,'보안','#4a3034',white,10)
  cell(p,458,26,50,16,s.stopped?'정차':'운행','#5c4a80',white,11)
  framed(p,2,48,60,17,'주 ATC',edge,back,yellow,11.5);text(p,'D001',84,57,12,yellow);text(p,'운전 화면',256,57,15,yellow)
  const x=92,dx=408/n
  pantographs(p,s,x,69,dx,'#d8e6b0',4)
  diamond(p,x-12,86,7,white)
  carDigits(f).forEach((name,i)=>{
    const u=x+i*dx
    rect(p,u,76,dx-1,20,green);text(p,name,u+dx/2,87,15,'#0d3a08',dx-6)
  })
  doors(p,k,s,x,101,dx,13,s.right,8);doors(p,k,s,x,117,dx,13,s.left,8)
  const label=(name:string,y:number)=>text(p,name,6,y,12.5,yellow,82,'left')
  label('우측문',108);label('좌측문',124);label('제동상태',142);label('제동통압',158);label('회    생',174)
  for(let i=0;i<n;i++){
    const u=x+i*dx,w=dx-6,c=s.brakes?.cars[i],bc=c?.bc??0,regen=c?.regen??0
    cell(p,u,135,w,14,bc>=.5||regen>0?'체결':'완해',bc>=.5||regen>0?'#ff5d4c':green,back,11)
    cell(p,u,151,w,14,kPa(bc),'#2f8f2a',white,12)
    if(motor[i])cell(p,u,167,w,14,Math.round(regen*100)+'%',yellow,back,11.5)
    else box(p,u,167,w,14,'#7a6a3a',back)
  }
  ;['A T C','V V V F','제동장치','S I V','공기압축'].forEach((name,i)=>label(name,197+17*i))
  const y=(i:number)=>190+17*i
  row(p,k,s,x,y(0),dx-1,14,11,i=>i===0||i===n-1?'정상':undefined)
  row(p,k,s,x,y(1),dx-1,14,11,i=>motor[i]?unpowered(s)?'OFF':'정상':undefined)
  row(p,k,s,x,y(2),dx-1,14,11,()=>'정상')
  supply(p,k,s,x,y(3),dx-1,14,11)
  row(p,k,s,x,y(4),dx-1,14,11,i=>compressors(s,i,'정지'))
  framed(p,6,284,92,50,'고장 정보','#c8e8f8','#4aa3d4',white,16);framed(p,176,284,92,50,'차량 상태','#c8e8f8','#4aa3d4',white,16)
  framed(p,388,284,118,50,'출고전 점검','#c8e8f8','#4aa3d4',white,16)
}

// ---- GTX-A, "운전 정보" ----
export function expressPage(p:Ctx,s:CabState){
  const back='#15171c',blue='#2453c8',grey='#aeb8c4',f=s.train,n=f.count,motor=motors(f)
  const k:Look={panel:back,line:grey,open:'#ffd23a',shut:'#2c3442',ok:'#2f6fd8',ink:white}
  rect(p,0,0,512,340,back)
  text(p,'운 전 정 보',256,15,19,white,180);text(p,clock(s),504,15,17,white,110,'right');line(p,grey,1,3,28,509,28)
  pairs(p,[['열차번호',s.number],['종 착 역',s.destination]],8,40,150,16,13,grey,white)
  pairs(p,[['다 음 역',s.next],['운전모드',s.ato?'ATO':'ETCS 수동']],182,40,150,16,13,grey,white)
  pairs(p,[['추진 / 제동',powering(s.notch)+' / '+braking(s.notch)+' %'],['제한속도',s.limit?s.limit+' km/h':'-']],356,40,148,16,13,grey,white,.5)
  line(p,grey,1,3,67,509,67)
  const x=66,dx=436/n,names=carDigits(f),y=92
  text(p,'가선전압',6,78,12,grey,60,'left');text(p,(unpowered(s)?'0.0':'25.0')+' kV',504,78,14,white,70,'right')
  line(p,white,2,x,y+20,x+12,y,x+n*dx-12,y,x+n*dx,y+20,x,y+20)
  names.forEach((name,i)=>{
    if(i)line(p,white,1.5,x+i*dx,y,x+i*dx,y+20)
    text(p,(i===0||i===n-1?'TC':motor[i]?'M':'T')+name+f.number.slice(2),x+(i+.5)*dx,y+11,12.5,white,dx-10)
    if(collector(f,i))line(p,white,1.5,x+(i+.35)*dx,y,x+(i+.5)*dx,y-7,x+(i+.65)*dx,y)
  })
  doors(p,k,s,x,118,dx,13,s.left,5);doors(p,k,s,x,134,dx,13,s.right,5)
  const side=(name:string,y:number)=>text(p,name,6,y,12,grey,56,'left')
  side('좌측문',125);side('우측문',141);side('추진제어',166);side('제동압력',186);side('회생제동',206);side('보조전원',226);side('공기압축',246);side('냉난방',266)
  for(let i=0;i<n;i++){
    const c=s.brakes?.cars[i],u=x+i*dx,w=dx-5
    if(motor[i]){
      cell(p,u,158,w,16,unpowered(s)?'차단':s.notch>0?powering(s.notch)+'%':'정상',unpowered(s)?'#b03a34':k.ok,white,12)
      box(p,u,198,w,16,grey,back);rect(p,u+1,199,(w-2)*Math.min(1,c?.regen??0),14,'#3fa66a')
      text(p,Math.round((c?.regen??0)*100)+'%',u+w/2,207,12)
    }
    cell(p,u,178,w,16,((c?.bc??0)/100).toFixed(1),(c?.bc??0)>=.5?'#a8722a':'#2c3442',white,12.5)
    cell(p,u,258,w,16,'24 ℃','#2c3442',white,11.5)
  }
  row(p,k,s,x,218,dx-3.5,16,12,i=>auxiliary(n,i)?'정상':undefined)
  row(p,{...k,ok:'#2c3442'},s,x,238,dx-3.5,16,12,i=>compressors(s,i,'정지'))
  line(p,grey,1,3,281,509,281);text(p,(s.stopped?s.next+' 정차':s.next+' 방면'),8,292,13.5,'#ffd98a',480,'left')
  ;['운전정보','고장정보','차량상태','제동정보','공조정보','서비스','검수'].forEach((name,i)=>framed(p,3+i*72.6,304,71,32,name,'#7fa2ee',i?blue:'#4f86f0',white,13.5))
}

// ---- Which monitor a train carries ----
export type Monitor='metro'|'nine'|'airport'|'rapid'|'amber'|'korail'|'korail-new'|'capsule'|'pair'|'incheon'|'express'
export function monitorOf(f:TrainSpec):Monitor{
  switch(f.code){
    case 'K2':case 'K3':case 'K4':case 'K5':return 'metro'
    case 'K6':case 'K7':return 'rapid'
    case 'K8':return 'amber'
    case 'K9':return 'nine'
    case 'Ke':case 'KeX':return 'airport'
    case 'K1':return f.number.startsWith('312')?'korail-new':'korail'
    case 'Ki':return 'korail-new'
    case 'Kc':case 'Kd':case 'Kf':case 'Kh':return 'korail'
    case 'Ka':return 'incheon'
    case 'Kb':return 'pair'
    case 'Ko':return 'express'
    default:return 'capsule'
  }
}
export function trainMonitor(p:Ctx,s:CabState){
  switch(monitorOf(s.train)){
    case 'metro':return metroPage(p,s)
    case 'nine':return generalPage(p,s)
    case 'airport':return generalPage(p,s,true)
    case 'rapid':return rapidPage(p,s)
    case 'amber':return amberPage(p,s)
    case 'korail':return korailPage(p,s)
    case 'korail-new':return korailNewPage(p,s)
    case 'pair':return pairPage(p,s)
    case 'incheon':return incheonPage(p,s)
    case 'express':return expressPage(p,s)
    case 'capsule':return capsulePage(p,s)
  }
}
