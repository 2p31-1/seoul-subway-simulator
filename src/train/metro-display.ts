// Displays on Seoul Metro cabs. Coordinates are screen pixels, separate from
// the physical panel geometry. Position always uses the timetable's station
// ordering, never the rotated Line 2 player route.
import type {CabDisplay} from '../seoul/dispatch.ts'
import type {ChangeoverState} from '../seoul/changeover.ts'
import type {BrakeBlend} from '../seoul/brake-blend.ts'
import type {TrainSpec} from './fleet.ts'
import {stock} from '../seoul/stock.ts'
import {label,rect} from './lcd.ts'

type Ctx=CanvasRenderingContext2D
export const metroDesk=(code:string)=>/^K[2-8]/.test(code)
const white='#f4f7fa',ink='#16263a',cyan='#80dffc',gold='#ffda4b',green='#87f443'
export const cabTime=(n:number)=>[n/3600,n/60%60,n%60].map((v,i)=>String(Math.floor(v)%(i?60:24)).padStart(2,'0')).join(':')
const time=cabTime
const handle=(n:number)=>n===-9?'EB':n<0?'B'+(-n):n>0?'P'+n:'N'
function disc(p:Ctx,x:number,y:number,r:number,c:string){
  p.fillStyle=c;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
}
function stroke(p:Ctx,c:string,width:number,...xy:number[]){
  p.strokeStyle=c;p.lineWidth=width;p.beginPath()
  for(let i=0;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.stroke()
}

// The switch legends describe the selected circuit, even while coasting
// through a dead section. They are not a measurement of catenary voltage.
// Reuse this part of the TGIS strip on the adjacent switch panel.
export const switchRegion=[4,296,208,40] as const
function approachDistance(s:ChangeoverState){
  if(!Number.isFinite(s.distance)||s.distance<=0)return ''
  // Only refresh the cab atlas once per 5 m when the train is coasting.
  return 5*Math.ceil(s.distance/5)+' m'
}
export function changeoverKey(s:ChangeoverState){
  return [s.power,s.signal,s.neutral,s.tractionBlocked,s.notice,approachDistance(s)].join('/')
}
function warningFill(s:ChangeoverState){
  return s.neutral?'#ffb63e':s.tractionBlocked?'#ff6e5c':gold
}
export function changeoverStrip(p:Ctx,s?:ChangeoverState){
  const [x,y,w,h]=switchRegion
  rect(p,0,y-2,512,340-y+2,'#101c2a')
  for(const [i,mode] of ['AC','DC','ATS','ATC'].entries()){
    const selected=s?.power===mode||s?.signal===mode
    const color=i<2&&s?.neutral?'#ffbb51':i<2?'#81eeb1':cyan
    rect(p,x+i*w/4,y,w/4-2,h,selected?color:'#283d4b',2)
    label(p,mode,x+i*w/4+w/8-1,y+h/2+1,22,selected?ink:'#a0aec3',w/4-6)
  }
  if(s?.notice){
    rect(p,215,y,293,h,warningFill(s))
    label(p,s.notice,362,y+h/2+1,23,ink,286)
  }else{
    for(const [i,tab] of ['종합','차량','출입문','설정'].entries()){
      rect(p,215+i*74,y,72,h,i?'#374760':'#16669c')
      label(p,tab,251+i*74,y+h/2+1,18,white,69)
    }
  }
}
export function changeoverAlert(p:Ctx,s:ChangeoverState,metro:boolean){
  if(!s.notice)return
  const distance=approachDistance(s)
  const warning=s.neutral?'절연구간':s.tractionBlocked?'역행 차단':s.requiredSignal!==s.signal?'신호 전환':'절환 예고'
  if(metro){
    rect(p,0,0,512,28,warningFill(s))
    label(p,s.notice,195,15,22,ink,370)
    label(p,distance||warning,447,15,22,ink,122)
  }else{
    rect(p,6,7,110,74,warningFill(s),4)
    label(p,warning,61,27,22,ink,104)
    label(p,distance||'확인',61,60,27,ink,104)
  }
}

export function metroSpeed(p:Ctx,speed:number,limit:number,notch:number,open:boolean,display?:CabDisplay){
  rect(p,0,0,512,340,'#d7e7e8')
  rect(p,0,0,512,27,'#40778c')
  label(p,'운행 정보',65,15,17)
  label(p,display?.ato?'ATO':'수동',273,15,17,gold)
  label(p,display?time(display.now):'',437,15,20)
  const cx=139,cy=155
  p.save();p.translate(cx,cy);p.scale(1,.77);p.translate(-cx,-cy)
  disc(p,cx,cy,122,'#8a9ea8');disc(p,cx,cy,117,'#f3f6f3')
  const a=(v:number)=>Math.PI*(.75+Math.min(v,120)/80)
  const point=(v:number,r:number)=>[cx+Math.cos(a(v))*r,cy+Math.sin(a(v))*r]
  for(let i=0;i<=120;i+=2){
    const major=i%10===0
    stroke(p,ink,major?3:1.4,...point(i,108),...point(i,major?97:102))
    if(major){
      const [x,y]=point(i,81)
      label(p,String(i),x,y,16,ink)
    }
  }
  if(limit)stroke(p,'#e53a2f',6,...point(limit,113),...point(limit,92))
  stroke(p,'#1465ac',5,...point(speed,-15),...point(speed,97))
  disc(p,cx,cy,11,ink);disc(p,cx,cy,5,'#85abbc')
  label(p,'km/h',cx,184,16,ink)
  label(p,''+Math.round(speed),cx,229,53,ink)
  p.restore()
  rect(p,273,37,33,234,'#344454')
  const n=Math.round(notch)
  for(let j=-9;j<=5;j++){
    const on=j===0||j>0&&n>=j||j<0&&n<=j
    rect(p,277,42+(5-j)*15,25,13,on?(j===0?white:j>0?'#50e888':gold):'#6c7a80')
  }
  const fields=['속도 제한',limit?limit+' km/h':'—','운전 모드',display?.ato?'자동':'수동','출입문',open?'열림':'닫힘','주간제어',handle(n),'제동',n<0?'체결':'완해']
  fields.forEach((s,i)=>{
    const x=316+97*(i%2),y=37+48*(i>>1)
    rect(p,x,y,92,44,i%2?(i===5&&open?'#ffd463':'#46d1dd'):'#bdced4',3)
    label(p,s,x+46,y+23,21,ink,86)
  })
  rect(p,0,286,512,54,'#f3f4ef')
  label(p,open?'출입문 열림':n===-9?'비상 제동':speed>limit&&limit?'제한 속도 초과':'출입문 닫힘',131,313,23,ink,248)
  label(p,'열차번호   '+(display?.number??'—'),387,313,18,ink,224)
}

// Match the scheduled visit, not just the station name. In particular, a
// delayed first visit to Eungam can occur after the second scheduled arrival.
function selectedVisit(display:CabDisplay,next:string){
  const {calls,callIndex,now}=display
  if(callIndex!==undefined)return callIndex
  const i=calls.findIndex(c=>c.name===next&&(c.departure||c.arrival)>=now-60)
  return i<0?calls.findLastIndex(c=>c.name===next):i
}

function overdue(seconds:number){
  const mins=Math.floor(seconds/60)
  return '지연 '+(mins?mins+'분 ':'')+Math.floor(seconds%60)+'초'
}

const effort=(v:number)=>v>0&&v<.01?'<1%':Math.round(v*100)+'%'

// Only visible numbers trigger an atlas upload. Recharge changes MR even
// with the controller and speed unchanged.
export function brakeKey(b:BrakeBlend){
  let key=Number(b.cutOut)+'/'+effort(b.air)+'/'+effort(b.regen)
  for(const c of b.cars)key+='/'+Math.round(c.bc)+','+Math.round(c.mr)+','+(c.motor?effort(c.regen):'-')
  return key
}

// Both desk families have a car diagram above the live pressure matrix.
// Keep each column centred on its own car. Regenerative effort belongs to
// powered vehicles only, and the footer shows the blend across the train.
export function brakeMatrix(p:Ctx,b:BrakeBlend,metro:boolean,notch:number,doors:string){
  const x=metro?59:68,y=metro?149:137,h=metro?24:28
  const dx=(metro?450:438)/b.cars.length
  const cell=(x:number,y:number,w:number,h:number,s:string,bg:string,fg:string,size:number)=>{
    rect(p,x,y,w-2,h-1,bg)
    label(p,s,x+(w-2)/2,y+h*.53,size,fg,w-5,600)
  }
  for(const [i,name] of ['BC kPa','MR kPa','회생'].entries())
    cell(4,y+i*h,x-4,h,name,'#234463',cyan,15)
  for(const [i,c] of b.cars.entries()){
    const u=x+i*dx
    const bc=Math.round(c.bc),mr=Math.round(c.mr)
    cell(u,y,dx,h,String(bc),bc?'#76542d':'#304764',bc?gold:white,17)
    cell(u,y+h,dx,h,String(mr),'#26435b',cyan,17)
    cell(u,y+2*h,dx,h,c.motor?effort(c.regen):'—',c.regen?'#165538':'#26364a',c.motor?green:'#8199ac',16)
  }
  const values=[notch===-9?'비상제동':handle(notch),b.cutOut?'회생제동 개방':'회생 '+effort(b.regen),'공기 '+effort(b.air),doors]
  const colors=[notch===-9?'#ff7152':cyan,b.cutOut?gold:'#abed52',b.air?gold:cyan,doors==='닫힘'?'#abed52':gold]
  for(const [i,title] of ['주간제어기','회생제동','공기제동','출입문'].entries()){
    if(!metro)cell(4+i*126,225,126,24,title,'#304764',cyan,16)
    cell(4+i*126,metro?224:250,126,metro?30:36,values[i],colors[i],ink,20)
  }
}

export function metroTgis(p:Ctx,f:TrainSpec,next:string,number:string,speed:number,notch:number,
  left:number,right:number,stopped:boolean,display?:CabDisplay,brakes?:BrakeBlend){
  const bg='#13233f',base='#234463',dim='#304764',ok='#abed52',alert='#ff7152'
  rect(p,0,0,512,340,bg)
  const cell=(x:number,y:number,w:number,h:number,s:string,bg:string,c=white,size=17)=>{
    rect(p,x,y,w,h,'#698aaa')
    rect(p,x+1,y+1,w-2,h-2,bg)
    label(p,s,x+w*.5,y+h*.53,size,c,w-4,550)
  }
  rect(p,4,4,75,56,'#0b334b')
  label(p,String(Math.round(speed)),41,23,33,white,71)
  label(p,'km/h',41,49,14,cyan)
  cell(80,4,129,27,display?.calls.length===0?'자유 운전':'열번 '+(display?.number||number),base,cyan)
  cell(210,4,100,27,f.number+'호',base,cyan)
  cell(311,4,77,27,display?.ato?'자동':'수동',base)
  cell(389,4,119,27,display?time(display.now):'',base,gold,19)
  cell(80,32,91,28,stopped?'정차역':'다음 역',dim)
  cell(172,32,216,28,next,bg,gold,21)
  cell(389,32,119,28,stopped?'정차':'운행',dim)

  // Door pairs follow the consist's actual opening fraction. The simulator
  // supplies one command per side, not independent car fault indications.
  const doors=[left,right],closed=doors.every(d=>d<=.01)
  const n=Math.round(notch)
  const dx=450/f.count
  const open=left>.01?right>.01?'양쪽 열림':'왼쪽 열림':right>.01?'오른쪽 열림':'닫힘'
  label(p,'호차',30,105,16,cyan)
  label(p,'좌문',30,77,16,white)
  label(p,'우문',30,136,16,white)
  for(let i=0;i<f.count;i++){
    const x=59+i*dx
    if(i)rect(p,x-4,102,6,5,'#98b5ca')
    rect(p,x,89,dx-3,32,i===0?'#72dfff':'#d0e2ec',i===0||i===f.count-1?7:2)
    label(p,String(i+1),x+(dx-3)*.5,106,21,ink)
    for(const [side,d] of doors.entries()){
      const y=67+59*side,width=(dx-2)/f.doors.length
      for(let j=0;j<f.doors.length;j++){
        const u=x+j*width
        rect(p,u,y,width-2,17,d>.01?gold:'#4f8d94')
        if(d>.01){
          const gap=1+d*(width-5)
          rect(p,u+(width-2-gap)/2,y+2,gap,13,bg)
        }
      }
    }
    if(!brakes){
      cell(x,149,dx-2,22,closed?'닫힘':'열림',closed?ok:gold,ink,15)
      cell(x,172,dx-2,22,handle(n),n===-9?alert:dim,n===-9?ink:white,16)
    }
  }
  if(brakes)brakeMatrix(p,brakes,true,n,open)
  else{
    label(p,'출입문',30,161,15,white)
    label(p,'지령',30,184,15,white)
    const values=[handle(n),n>0?'역행':n<0?'제동':'중립',n===-9?'비상제동':n<0?'체결':'완해',open]
    const lights=[n===-9?alert:cyan,n===-9?alert:n<0?gold:n>0?ok:cyan,n===-9?alert:n<0?gold:ok,closed?ok:gold]
    ;['주간제어기','운전 지령','제동','출입문'].forEach((s,i)=>{
      cell(4+i*126,199,125,24,s,base)
      cell(4+i*126,224,125,30,values[i],lights[i],ink,20)
    })
  }
  const call=display?.calls[selectedVisit(display,next)]
  cell(4,258,250,35,call?'도착 '+(call.arrival?time(call.arrival):'—'):'자유 운전',base,white,20)
  cell(255,258,253,35,call?'출발 '+(call.departure?time(call.departure):'—'):'시각표 없음',base,white,20)
  ;['종합','차량','출입문','제동','공조','설정','정보'].forEach((s,i)=>cell(4+i*72,301,71,35,s,i===0?'#1890c7':'#405483',white,16))
}

// Rounded rectangular loop, or a continuous serpentine for through routes.
// Distance is expressed as a fractional stop index so the last-to-first
// segment of the circle can interpolate in either direction.
export function tracePosition(loop:boolean,count:number,position:number){
  const t=loop?((position%count)+count)%count/count:Math.max(0,Math.min(1,position/Math.max(1,count-1)))
  const rows=loop||count<=31?2:3
  const height=277/(rows-1),radius=loop?47:height/2
  const x=76+radius,y=163,width=896-2*x
  const bend=Math.PI*radius
  const total=width*rows+(rows-1)*(bend+height-2*radius)+(loop?bend+height-2*radius:0)
  let u=t*total
  for(let j=0;j<rows;j++){
    const sign=j%2?-1:1,base=y+j*height,from=sign===1?x:x+width,to=from+sign*width
    if(u<=width||!loop&&j===rows-1)return {x:from+u*sign,y:base,a:sign===1?0:Math.PI}
    u-=width
    const dy=loop&&j===1?-1:1
    const v=height-2*radius
    if(u<=bend+v){
      const straight=u>bend/2&&u<=bend/2+v
      const a=straight?Math.PI/2:(u-(u>bend/2?v:0))/radius
      const delta=straight?u-bend/2:u>bend/2?v:0
      return {x:to+sign*radius*Math.sin(a),y:base+dy*(radius*(1-Math.cos(a))+delta),a:Math.atan2(dy*Math.sin(a),sign*Math.cos(a))}
    }
    u-=bend+v
  }
  return {x,y,a:0}
}

// The two Eungam calls occupy one physical point. Draw the one-way
// loop first, then follow the trunk across two rows to Sinnae.
export function eungamPosition(count:number,position:number){
  const join=212,base=260,r=80,span=506,bend=90
  if(position<6){
    const a=position*Math.PI/3
    return {x:join-r+r*Math.cos(a),y:base-r*Math.sin(a),a:-a-Math.PI/2}
  }
  const u=(position-6)/(count-7)*(span*2+bend*Math.PI)
  if(u<=span)return {x:join+u,y:base,a:0}
  const t=Math.min(Math.PI,(u-span)/bend)
  return {x:join+span+bend*Math.sin(t)-Math.max(0,u-span-bend*Math.PI),y:base+bend*(1-Math.cos(t)),a:t}
}

type Nearby=CabDisplay['others'][number]
// Compare fractional station indices along the selected corridor. These
// values are timetable estimates, not measured distances or headways.
export function adjacentTrains(code:string,d:CabDisplay){
  let ahead:Nearby|undefined,behind:Nearby|undefined
  let front=Infinity,back=-Infinity
  const n=d.stations.length,dir=d.markerDir??d.dir
  for(const train of d.others){
    if(train.dir!==dir)continue
    let offset=(train.position-d.position)*dir
    // On the circle assign each train to its nearer side. Never present
    // the same train as both preceding and following after midnight.
    if(code==='K2'&&Math.abs(offset)>n/2)offset-=Math.sign(offset)*n
    if(offset>0&&offset<front){ahead=train;front=offset}
    if(offset<0&&offset>back){behind=train;back=offset}
  }
  return {ahead,behind}
}

function trafficStrip(p:Ctx,code:string,d:CabDisplay){
  const {ahead,behind}=adjacentTrains(code,d)
  const {stations,number,position,markerDir,dir,stopped,delaySeconds}=d
  const own={number,position,dir:markerDir??dir,stopped}
  const slot=(x:number,caption:string,t?:Nearby)=>{
    const self=t===own,c=self?gold:cyan
    rect(p,x,527,294,62,self?'#1c497b':'#243b61',4)
    label(p,caption,x+49,544,17,c,87)
    if(!t){
      label(p,'—',x+151,560,21,white)
      return
    }
    const at=t.stopped?Math.round(t.position):t.dir>0?Math.floor(t.position)+1:Math.ceil(t.position)-1
    const i=code==='K2'?(at+stations.length)%stations.length:Math.max(0,Math.min(stations.length-1,at))
    const name=stations[i]
    label(p,t.number,x+49,572,21,white,89)
    label(p,self&&delaySeconds?overdue(delaySeconds):self?'현재 위치':'시각표 추정',
      x+192,544,17,self&&delaySeconds?'#ff9c75':c,188)
    label(p,name+(t.stopped?' 정차':' 방면'),x+192,572,23,self?gold:white,187)
    stroke(p,'#4d6086',1,x+96,534,x+96,582)
  }
  slot(4,'후속',behind)
  slot(301,'본 열차',own)
  slot(598,'선행',ahead)
}

export function trafficDisplay(p:Ctx,code:string,dispatch:CabDisplay){
  const {stations,position,others,dir,number}=dispatch
  const n=stations.length,loop=code==='K2',line=stock[code.slice(0,2)][2]
  const point=(i:number)=>code==='K6'?eungamPosition(n,i):tracePosition(loop,n,i)
  const route=loop?'2호선  '+(dir===1?'내선순환':'외선순환'):code[1]+'호선  '+(stations[dir===1?n-1:0]||'')+' 방면'
  rect(p,0,0,896,594,'#101b3f')
  rect(p,0,0,896,53,'#15254a')
  label(p,'열차위치정보',139,28,26,white,226)
  label(p,time(dispatch.now),448,28,35,gold)
  label(p,'서울교통공사',764,28,23)
  rect(p,0,54,896,43,'#324b8a')
  rect(p,12,59,125,33,'#b63866',11)
  label(p,number,75,77,23)
  label(p,route,305,77,23,white,305)
  label(p,'시각표 기준  '+others.length+'개 열차',728,77,21,white,310)
  if(!n)return
  p.lineWidth=10;p.strokeStyle=line;p.beginPath()
  for(let i=0;i<=220;i++){
    const q=point(i*(loop?n:n-1)/220)
    p.lineTo(q.x,q.y)
  }
  p.stroke()
  for(let i=0;i<n;i++){
    if(code==='K6'&&!i)continue
    const q=point(i)
    disc(p,q.x,q.y,6,white);disc(p,q.x,q.y,3.6,line)
    p.save()
    const side=Math.abs(Math.sin(q.a))>.43
    const angle=side?-.71:-.62
    const outside=q.x<448?-1:1
    const x=side?q.x+44*outside:q.x
    const y=q.y+(side?0:q.y>410?40:-41)
    if(code==='K6'&&i===6)p.translate(q.x+9,q.y-45)
    else if(code==='K6'&&i<6)p.translate(q.x+(i===3?-13:0),q.y+(i<3?-39:39))
    else p.translate(Math.max(31,Math.min(864,x)),y)
    p.rotate(angle)
    label(p,stations[i],0,0,n>47?16:17,white,n>30?54:70,550)
    p.restore()
  }
  const marker=(at:number,direction:number,own:boolean,stopped?:boolean)=>{
    const q=point(at)
    p.save();p.translate(q.x,q.y);p.rotate(q.a+Math.PI*(direction<0?1:0))
    p.translate(0,own?15:13)
    const color=own?gold:stopped?'#ecf9ff':cyan
    p.fillStyle=color
    p.beginPath();p.moveTo(own?13:10,0);p.lineTo(-8,-7);p.lineTo(-8,7);p.closePath();p.fill()
    if(stopped)rect(p,-8,-7,4,14,own?gold:'#ecf9ff')
    if(own){
      p.strokeStyle=gold;p.lineWidth=4;p.beginPath();p.arc(0,-15,12,0,2*Math.PI);p.stroke()
      disc(p,0,-15,6,gold)
    }
    p.restore()
  }
  for(const train of others)marker(train.position,train.dir,false,train.stopped)
  marker(position,dispatch.markerDir??dir,true,dispatch.stopped)
  trafficStrip(p,code,dispatch)
}
export function runCard(p:Ctx,display:CabDisplay,next:string,code:string){
  const free=!display.calls.length
  rect(p,0,0,304,594,'#f4f1e6')
  label(p,free?'정차역 일람표':'열차 운전시각표',152,34,24,ink)
  label(p,code[1]+'호선',49,67,18,ink)
  label(p,(free?'차량번호   ':'열차번호   ')+display.number,191,67,19,ink,200)
  const arr=free?(display.itinerary??display.stations).map(name=>({name,arrival:0,departure:0})):display.calls
  if(free){
    if(!display.itinerary){
      if(display.dir<0)arr.reverse()
      if(code==='K2'&&arr.length)arr.push(arr[0])
    }
  }
  const selected=free?display.callIndex??arr.findIndex(c=>c.name===next):selectedVisit(display,next)
  const first=Math.max(0,Math.min(selected-3,arr.length-16))
  const lines=arr.slice(first,first+16)
  const grid='#777c78'
  const cols=free?[6,67,298]:[6,103,200,298]
  rect(p,6,88,292,31,'#d4d8d1')
  const headers=free?['순번','역    명']:['역  명','도  착','출  발']
  headers.forEach((s,i)=>label(p,s,(cols[i]+cols[i+1])/2,104,17,ink))
  lines.forEach((c,i)=>{
    const y=119+28*i,active=first+i===selected
    if(active){
      rect(p,6,y,292,28,'#ffcea9')
      rect(p,6,y,cols[1]-6,28,'#b7382c')
    }else if(i%2)rect(p,6,y,292,28,'#e9e7dc')
    if(free){
      label(p,String(first+i+1),37,y+15,17,active?white:ink)
      label(p,c.name,183,y+15,19,ink,220)
    }else{
      label(p,c.name,55,y+15,17,active?white:ink,91)
      label(p,c.arrival?time(c.arrival):'—',152,y+15,18,ink,90)
      label(p,c.departure?time(c.departure):'—',249,y+15,18,ink,90)
    }
    stroke(p,grid,1,6,y,298,y)
  })
  const bottom=119+28*lines.length
  for(const x of cols)stroke(p,grid,1,x,88,x,bottom)
  for(const y of [88,bottom])stroke(p,grid,1,6,y,298,y)
  const foot=free?'자유 운전   ·   지정 시각표 없음':(first+1)+' – '+(first+lines.length)+'  /  '+arr.length+' 역'
  label(p,foot,152,bottom+14,15,ink,250)
}

// No brake pipe is simulated. The third dial compares the first powered car
// against the leading car instead of drawing a fictional BP reading.
export function pressureGauge(p:Ctx,index:number,brakes?:BrakeBlend){
  const car=index===2?(brakes?.cars.findIndex((c,i)=>i>0&&c.motor)??-1):0
  const mr=index===1,max=mr?1200:600
  const kPa=brakes?.cars[car]?.[mr?'mr':'bc']
  const angle=(i:number)=>Math.PI*(.75+i*.05)
  const point=(i:number,r:number)=>[59+Math.cos(angle(i))*r,59+Math.sin(angle(i))*r]
  disc(p,59,59,57,'#878981')
  disc(p,59,59,54,'#efece0')
  for(let i=0;i<=30;i++){
    stroke(p,ink,i%5?1:2,...point(i,50),...point(i,i%5?46:42))
    if(i%5===0){
      const [x,y]=point(i,35)
      label(p,String(i*max/30),x,y,8,ink,21,550)
    }
  }
  label(p,(mr?'MR':'BC')+(car>=0?' '+(car+1):''),59,40,10,ink,33)
  label(p,'kPa',59,78,10,ink,30)
  rect(p,44,86,30,15,'#323741',2)
  label(p,kPa===undefined?'—':String(Math.round(kPa)),59,94,12,white,28)
  if(kPa!==undefined){
    const value=30*Math.max(0,Math.min(max,kPa))/max
    stroke(p,'#922528',2.3,...point(value,-8),...point(value,42))
  }
  disc(p,59,59,4,ink)
}

// Older Line 6 panel with luminous segmented speed arc and digital centre.
export function arcSpeed(p:Ctx,speed:number,limit:number,notch:number,display?:CabDisplay){
  rect(p,0,0,512,340,'#161921')
  p.save();p.translate(256,167);p.scale(1,.69)
  disc(p,0,0,156,'#6f7378');disc(p,0,0,150,'#07090e')
  const pos=(i:number,r:number)=>[Math.cos(Math.PI*(.75+i*.015))*r,Math.sin(Math.PI*(.75+i*.015))*r]
  for(let i=0;i<=100;i++){
    const c=i<=speed?'#ffc32c':i<=limit?'#e44e2f':'#343844'
    stroke(p,c,4,...pos(i,122),...pos(i,144))
    if(i%10===0){
      const [x,y]=pos(i,101)
      label(p,String(i),x,y,17,white)
    }
  }
  label(p,String(Math.round(speed)),0,0,73,'#ed4827')
  label(p,'km/h',0,45,16)
  label(p,display?.ato?'ATO':'수동',0,101,24,green)
  p.restore()
  label(p,handle(notch),46,68,31,cyan,83)
  label(p,'제한',456,46,20)
  label(p,String(limit),458,82,32,gold,81)
  label(p,display?time(display.now):'',256,316,22)
}

// Indicators use the same door thresholds and speed rounding as the LCD.
// Their meanings follow available simulation signals, not individual relays.
export const cabLamps=['비상제동','출입문 닫힘','속도 초과','역행','제동','정차']
export function cabIndicators(speed:number,limit:number,notch:number,open:boolean,stopped:boolean){
  return [notch===-9,!open,limit>0&&speed>limit+.4,notch>0,notch<0,stopped]
}
export function annunciator(p:Ctx,i:number,on:boolean){
  const c=i===0||i===2?'#ff4430':i===1||i===3?'#34ef9d':'#ffcc34'
  const off=i===0||i===2?'#702620':i===1||i===3?'#135337':'#7a531c'
  disc(p,10.5,11,8.25,on?c:off)
  disc(p,9,8.5,5.6,on?'rgba(255,255,194,.26)':'rgba(248,246,213,.065)')
  disc(p,8,6,2.4,'rgba(255,255,255,.23)')
}
export function digitalRepeater(p:Ctx,speed:number){
  const digits=String(Math.round(speed)).padStart(3,'0')
  const masks=[63,6,91,79,102,109,125,7,127,111]
  for(let i=0;i<3;i++){
    const x=15+i*34,mask=masks[Number(digits[i])]
    const segments=[[0,8,21,8],[22,9,22,28],[22,31,22,51],[0,52,21,52],[0,31,0,51],[0,9,0,28],[0,30,21,30]]
    segments.forEach(([x0,y0,x1,y1],j)=>stroke(p,mask&(1<<j)?'#ff3063':'#401928',5,x+x0,y0,x+x1,y1))
  }
}
