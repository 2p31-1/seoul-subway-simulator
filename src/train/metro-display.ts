// Displays on Seoul Metro cabs. Coordinates are screen pixels, separate from
// the physical panel geometry. Position always uses the timetable's station
// ordering, never the rotated Line 2 player route.
import type {CabDisplay} from '../seoul/dispatch.ts'
import type {TrainSpec} from './fleet.ts'
import {stock} from '../seoul/stock.ts'
import {label,rect} from './lcd.ts'

type Ctx=CanvasRenderingContext2D
export const metroDesk=(code:string)=>/^K[2-8]/.test(code)
const white='#f4f7fa',ink='#16263a',cyan='#80dffc',gold='#ffda4b',green='#87f443'
const time=(n:number)=>[n/3600,n/60%60,n%60].map((v,i)=>String(Math.floor(v)%(i?60:24)).padStart(2,'0')).join(':')
const handle=(n:number)=>n===-9?'EB':n<0?'B'+(-n):n>0?'P'+n:'N'
function disc(p:Ctx,x:number,y:number,r:number,c:string){
  p.fillStyle=c;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
}
function stroke(p:Ctx,c:string,width:number,...xy:number[]){
  p.strokeStyle=c;p.lineWidth=width;p.beginPath()
  for(let i=0;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.stroke()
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

export function metroTgis(p:Ctx,f:TrainSpec,next:string,number:string,speed:number,notch:number,
  left:number,right:number,stopped:boolean,display?:CabDisplay){
  rect(p,0,0,512,340,'#1b2441')
  const cell=(x:number,y:number,w:number,h:number,s:string,bg:string,c=white,size=15)=>{
    rect(p,x,y,w,h,'#7190ab')
    rect(p,x+1,y+1,w-2,h-2,bg)
    label(p,s,x+w*.5,y+h*.53,size,c,w-4,550)
  }
  cell(2,3,60,51,String(Math.round(speed)),'#1b4e67',white,33)
  const info=['열번 '+(display?.number||number),f.number+'호',display?.ato?'자동':'수동',display?time(display.now):'',
    stopped?'정차':'다음 역',next,'주간제어기',handle(notch)]
  info.forEach((s,i)=>cell(63+i%4*112,3+(i>>2)*26,112,25,s,'#233c58',i>3?gold:cyan))
  const two=f.code==='K2'
  const closed=left<=.01&&right<=.01
  const rows=two?[notch>0,notch<0,closed,stopped]:[notch>0,notch<0,!left&&!right,notch===-9]
  const values=[notch>0?handle(notch):'—',notch<0?handle(notch):'완해',closed?'닫힘':'열림',stopped?'정차':'운행']
  const dx=453/f.count
  for(let i=0;i<f.count;i++){
    const x=54+i*dx
    label(p,String(i+1),x+dx*.5,68,14)
    rect(p,x,78,dx-2,23,'#d7ded8',i===0||i===f.count-1?6:2)
    for(let j=0;j<4;j++)rect(p,x+3+j*(dx-6)/4,83,(dx-13)/4,9,'#476075')
    disc(p,x+.24*dx,102,4,'#90afc9');disc(p,x+.73*dx,102,4,'#90afc9')
    for(let j=0;j<f.doors.length;j++){
      for(const [n,door] of [left,right].entries()){
        const d=(dx-3)/f.doors.length
        rect(p,x+d*j,115+n*19,d-2,16,door>.01?gold:'#537b84')
      }
    }
    for(const [j,on] of rows.entries()){
      const y=162+j*24
      const lit=two?j===1&&notch===-9?'#f96454':'#9ade53':j===3?'#eb4d3e':green
      rect(p,x,y,dx-2,20,on?lit:'#334865')
      if(two){
        label(p,values[j],x+(dx-2)/2,y+11,15,on?ink:'#c7d5e6',dx-6,600)
      }
    }
  }
  for(const [i,s] of ['편성','좌문','우문','역행','제동',two?'출입':'닫힘',two?'운행':'비상'].entries())
    label(p,s,27,i===0?90:i<3?104+i*19:100+i*24,15,white,47)
  const call=display?.callIndex!==undefined?display.calls[display.callIndex]:
    display?.calls.find(c=>c.name===next&&(c.departure||c.arrival)>=display.now-30)
  const row=call?[next,'도착 '+(call.arrival?time(call.arrival):'—'),'출발 '+(call.departure?time(call.departure):'—')]:
    [next,stopped?'정차 중':'운행 중',left?'왼쪽 열림':right?'오른쪽 열림':'닫힘']
  row.forEach((s,i)=>cell(4+i*168,265,167,29,s,'#113b5b',gold,18))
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
  if(position<6){
    const a=position*Math.PI/3,r=91
    return {x:148+r*Math.cos(a),y:277-r*Math.sin(a),a:-a-Math.PI/2}
  }
  const u=(position-6)/(count-7)*(506*2+95*Math.PI)
  if(u<=506)return {x:239+u,y:277,a:0}
  const t=Math.min(Math.PI,(u-506)/95)
  return {x:745+95*Math.sin(t)-Math.max(0,u-506-95*Math.PI),y:372-95*Math.cos(t),a:t}
}

export function trafficDisplay(p:Ctx,code:string,dispatch:CabDisplay){
  const {stations,position,others,dir,number}=dispatch
  const n=stations.length,loop=code==='K2',line=stock[code.slice(0,2)][2]
  const point=(i:number)=>code==='K6'?eungamPosition(n,i):tracePosition(loop,n,i)
  const route=loop?'2호선  '+(dir===1?'내선순환':'외선순환'):code[1]+'호선  '+(stations[dir===1?n-1:0]||'')+' 방면'
  rect(p,0,0,896,594,'#101b3f')
  rect(p,0,0,896,53,'#15254a')
  label(p,'열차위치정보',139,28,25,white,226)
  label(p,time(dispatch.now),448,28,35,gold)
  label(p,'서울교통공사',764,28,23)
  rect(p,0,54,896,43,'#324b8a')
  rect(p,12,59,125,33,'#b63866',11)
  label(p,number,75,77,23)
  label(p,route,305,77,23,white,305)
  label(p,'시각표 기준  '+others.length+'개 열차',718,77,20,white,310)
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
    const side=Math.abs(Math.sin(q.a))>.38
    if(code==='K6'&&i<6)p.translate(q.x+(i===3?-13:0),q.y+(i<3?-35:35))
    else if(!loop&&side)p.translate(q.x+(q.x<448?-43:43),q.y)
    else p.translate(q.x+Math.sin(q.a)*39,q.y-Math.cos(q.a)*39)
    p.rotate(side&&loop?-.8:-.49)
    label(p,stations[i],0,0,n>47?13:15,white,n>30?51:72,500)
    p.restore()
  }
  const marker=(at:number,direction:number,own:boolean)=>{
    const q=point(at)
    p.save();p.translate(q.x,q.y);p.rotate(q.a+Math.PI*(direction<0?1:0))
    p.translate(0,own?14:13)
    p.fillStyle=own?gold:'#bfedf7'
    p.beginPath();p.moveTo(12,0);p.lineTo(-8,-7);p.lineTo(-7,7);p.closePath();p.fill()
    if(own){
      p.strokeStyle=gold;p.lineWidth=3;p.beginPath();p.arc(0,-14,12,0,2*Math.PI);p.stroke()
    }
    p.restore()
  }
  for(const train of others)marker(train.position,train.dir,false)
  marker(position,dispatch.markerDir??dir,true)
  const tabs=['열차위치','운행시간','열차정보','운행공지','운행기록','환경설정','화면전환']
  tabs.forEach((s,i)=>{
    rect(p,4+i*127,535,124,54,i?'#293c65':'#2276ac',6)
    label(p,s,66+i*127,563,20,i?white:gold,112)
  })
}
export function runCard(p:Ctx,display:CabDisplay,next:string,code:string){
  rect(p,0,0,304,594,'#ece9df')
  label(p,display.calls.length?'열차 운전시각표':'정차역 일람표',152,31,25,ink)
  label(p,'열차번호   '+display.number,152,65,18,ink)
  const free=!display.calls.length
  const arr=free?(display.itinerary??display.stations).map(name=>({name,arrival:0,departure:0})):display.calls
  if(free){
    if(!display.itinerary){
      if(display.dir<0)arr.reverse()
      if(code==='K2')arr.push(...arr.slice(0,16))
    }
    label(p,'자유 운전   ·   지정 시각표 없음',152,572,15,ink)
  }
  const i=arr.findIndex(c=>c.name===next&&(free||(c.departure||c.arrival)>=display.now-60))
  const selected=display.callIndex??(i<0?arr.findLastIndex(c=>c.name===next):i)
  const first=Math.max(0,Math.min(selected-3,arr.length-16))
  const lines=arr.slice(first,first+16)
  for(const [i,s] of ['역  명','도  착','출  발'].entries())label(p,s,53+i*98,102,16,ink)
  lines.forEach((c,i)=>{
    const y=119+28*i
    if(first+i===selected){
      rect(p,6,y,292,28,'#ffcea9')
      if(code.startsWith('K2'))rect(p,6,y,97,28,'#d55346')
    }
    label(p,c.name,55,y+15,code.startsWith('K2')?16:15,first+i===selected&&code.startsWith('K2')?white:ink,90)
    label(p,c.arrival?time(c.arrival):'—',152,y+15,17,ink,88)
    label(p,c.departure?time(c.departure):'—',249,y+15,17,ink,88)
    stroke(p,'#91958e',1,6,y,298,y)
  })
  for(const x of [6,103,200,298])stroke(p,'#91958e',1,x,88,x,119+28*lines.length)
  for(const y of [88,119+28*lines.length])stroke(p,'#91958e',1,6,y,298,y)
}

// Illustrative analogue scales. The brake-cylinder pointer follows applied
// braking demand; the game does not simulate the full pneumatic circuit.
export function pressureGauge(p:Ctx,index:number,notch:number){
  const angle=(i:number)=>Math.PI*(.75+i*.05)
  const point=(i:number,r:number)=>[59+Math.cos(angle(i))*r,59+Math.sin(angle(i))*r]
  disc(p,59,59,57,'#878981')
  disc(p,59,59,54,'#efece0')
  for(let i=0;i<=30;i++){
    stroke(p,ink,i%5?1:2,...point(i,50),...point(i,i%5?46:42))
    if(i%5===0){
      const [x,y]=point(i,35)
      label(p,String(i/5*(index===0?100:200)),x,y,8,ink,21,550)
    }
  }
  label(p,['BC','MR','BP'][index],59,40,10,ink,25)
  label(p,'kPa',59,80,10,ink,30)
  const value=index===0?Math.max(0,-notch)*2.7:index===1?22:12.5
  stroke(p,'#922528',2.3,...point(value,-8),...point(value,42))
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
