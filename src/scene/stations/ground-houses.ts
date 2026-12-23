import type {Course,Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {finish,repeats} from './line2-finish.ts'
import {vergeLand} from '../verge.ts'
import {crossSection} from '../wayside.ts'

// Uncheon, Imjingang and Dorasan stand on the ground beyond Munsan. Their
// platforms lead straight into a house beside the track. Nothing crosses over
// the rails. Uncheon: photographs 19318, 29542, 31406, 31407, 36946, 36948.
// Imjingang: 29545, 31412, 31413, 34833, 36952. Dorasan: 24489, 25740, 26021,
// 27026, 26352. The side of the town and the places along the line follow the
// OpenStreetMap footprints listed in `sites`. Sizes are read off doors and
// are estimates. The model has a platform on each side of two tracks. The one
// away from the house has a plain porch, which is not in any photograph.
type House={
  /** World point on the axis of the door. */
  x:number,z:number
  long:number,deep:number,high:number
  wall:number,floor:number,roof:number
  form:'brick'|'shed'|'arch'|'tile'
  /** The far platform is reached by a footbridge, not by a gate of its own. */
  bridge?:boolean
  sites:string[]
}
const houses:Record<string,House>={
  K336:{x:-18390.7,z:-34851,long:22,deep:8.4,high:3.9,wall:0xcaa684,floor:0xa39c92,roof:0x8d9092,form:'brick',sites:['-18393 -34849']},
  K337:{x:-20212.2,z:-35785.2,long:27,deep:13.2,high:4.5,wall:0xc9cbca,floor:0xaaa9a4,roof:0x7b8084,form:'shed',sites:['-20212 -35788']},
  K338:{x:-23771.8,z:-36956.4,long:62,deep:27,high:7.2,wall:0x6fa3a4,floor:0xb4b1a9,roof:0x8d8478,form:'arch',sites:['-23702 -36920']},
  // Sindap: 23383, 23385, 23387, 28291.
  '211-2':{x:6127,z:-417.8,long:23,deep:13,high:6.6,wall:0xe3e5e4,floor:0x7e8183,roof:0xd5d8d8,form:'tile',bridge:true,sites:['6124 -425']}
}
const rowOf=(line:string,code:string)=>line==='KcN'||line==='KcD'||line==='K2S'&&code==='211-2'?houses[code]:undefined
export const groundStation=(line:string,code:string)=>!!rowOf(line,code)
/** Footprints drawn here instead of with the generic town. */
export const groundSite=(line:string,x:number,z:number)=>
  Object.entries(houses).some(([code,h])=>rowOf(line,code)&&h.sites.includes(x+' '+z))

export const doorWidth=5.2
/** How far the floor goes on behind the platform edge. */
const room=6.4,porch=3.4
export type Gate={d:number,/** Side of the tracks with the house. */town:number,/** Half the length of the house. */half:number,bridge?:boolean}
export function groundGate(c:Course,st:Platform):Gate|undefined{
  const row=rowOf(c.line.code,st.stop.code)
  if(!row)return
  const {d,q}=crossSection(c,row.x,row.z,st.d)
  return {d,town:q>gapAt(c,d)/2?1:-1,half:row.long/2,bridge:row.bridge}
}
/** From just inside the platform to the middle of the hall behind it. */
export const groundWay=(town:boolean)=>town?room-1.6:porch-.9

/** The house beside one platform, whose outer edge lies at `edge`. */
export function groundHouse(b:Batch,st:Platform,edge:number,s:number,f:number,exterior?:string){
  const c=b.course,row=rowOf(c.line.code,st.stop.code),gate=groundGate(c,st)
  if(!row||!gate)return
  const {d,town}=gate,q=(v:number)=>edge+s*v
  const under=(v:number)=>{
    const p=c.place(d,q(v)*c.layoutSign(d),0),y=vergeLand.get(c)?.ground?.(p.x,p.z)
    return Math.min(f-.6,y===undefined?-2.2:y-c.frame(d).y)
  }
  // Boxes from u to w along the line and from v to z away from the platform.
  const box=(key:string,u:number,w:number,v:number,z:number,low:number,high:number,color:number)=>
    b.box(key,d+(u+w)/2,q((v+z)/2),(low+high)/2,Math.abs(z-v),high-low,w-u,color)
  const half=doorWidth/2
  const steps=(from:number,wide:number,low:number)=>{
    const n=Math.ceil((f-low)/.16),rise=(f-low)/n
    for(let i=0;i<n;i++){
      const top=f-(i+1)*rise
      box('granite',-wide,wide,from+.32*i,from+.32*(i+1),low-.5,top,i%2?0xbab7af:0xc4c1b9)
    }
    for(const o of [-1,1])b.rod('steel',b.coord(d+o*wide,q(from),f+.92),b.coord(d+o*wide,q(from+.32*n),low+.92),.035,0x90989b)
    return from+.32*n
  }
  if(s!==town&&row.bridge)return
  if(s!==town){
    // Estimated: a landing with rails, a light roof and steps to the ground.
    const low=under(porch+3)
    box('granite',-half,half,0,porch,low-.5,f,row.floor)
    for(const o of [-1,1]){
      for(const h of [.5,1.08])b.rod('steel',b.coord(d+o*half,q(.1),f+h),b.coord(d+o*half,q(porch),f+h),.03,0x8d9499)
      for(const v of [.2,porch-.15])box('steel',o*half-.07,o*half+.07,v-.07,v+.07,f,f+2.9,0xaeb4b8)
    }
    box('base',-half-.3,half+.3,-.1,porch+.4,f+2.9,f+3.06,row.roof)
    if(f-low<5)steps(porch,half-.2,low)
    return
  }
  const {long,deep,wall}=row,a=-long/2,z=long/2,low=under(deep+3),base=low-.6,head=f+2.75,top=f+row.high
  // Mass of the house around the room behind the door.
  box('base',a,z,.12,deep,base,f-.14,0xa8a59d)
  box('granite',-half,half,0,room,f-.14,f,row.floor)
  const brick=row.form==='brick'
  for(const [u,w,y] of [[a,-half,f-.14],[half,z,f-.14],[-half,half,head+.12]]){
    box('base',u,w,.12,deep,y,top,wall)
    if(brick)for(const v of [.105,deep+.015])b.sweep(finish(b.kit,'brick'),d+u,d+w,[[q(v),y],[q(v),top]],wall,repeats.brick)
  }
  box('base',-half,half,.12,room,head,head+.12,0xe2e2de)
  for(const o of [-.9,.9])box('lamp',o-.6,o+.6,room/2-.08,room/2+.08,head-.03,head,0xf6f3e8)
  // Walls of the room.
  for(const o of [-1,1])box('base',o*half-.03,o*half+.03,.12,room,f,head,wall)
  // Street doors: glass in steel frames, with the daylight behind them.
  box('light',-half,half,room-.05,room,f,head,0xc4d4d6)
  for(let i=0;i<=4;i++)box('steel',-half+doorWidth*i/4-.045,-half+doorWidth*i/4+.045,room-.14,room-.05,f,head,0x8d9598)
  box('steel',-half,half,room-.14,room-.05,f+2.16,f+2.26,0x8d9598)
  if(room<deep)box('base',-half,half,room,deep,f-.14,head+.12,wall)
  // Four fare gates in line with the doors of the room.
  for(let i=0;i<4;i++){
    const u=-1.62+i*1.08
    box('steel',u-.1,u+.1,1.5,2.9,f,f+.98,0xc3c7c8)
    box('rubber',u-.085,u+.085,1.62,2.78,f+.98,f+1,0x24303a)
    box('paint',u-.104,u+.104,1.5,1.56,f+.55,f+.9,row.form==='tile'?0x3f9a63:0x2a5ba6)
  }
  // Face to the square, doors and steps.
  const front=deep
  if(row.form==='brick'){
    // Windows with pale frames either side of a glazed entrance.
    for(const u of [-8.2,-5.2,5.2,8.2])for(const v of [.11,front]){
      box('paint',u-1.05,u+1.05,v-.05,v+.05,f+.95,f+2.55,0xd9dad7)
      box('glass',u-.95,u+.95,v-.07,v+.07,f+1.05,f+2.45,0x6d8486)
    }
    box('base',a-.7,z+.7,-.2,front+1.7,top,top+.26,row.roof)
    box('steel',a-.72,z+.72,front+1.7,front+1.76,top-.06,top+.3,0xbfc3c4)
  }else if(row.form==='tile'){
    // White panels below, a wide blue window above the doors.
    for(let u=a+1.9;u<z;u+=1.9)box('paint',u-.012,u+.012,front,front+.012,low,top,0xb4b9b9)
    for(let y=low+1.2;y<top;y+=1.2)box('paint',a,z,front,front+.012,y-.012,y+.012,0xb4b9b9)
    box('light',-7,z-.6,front+.01,front+.06,f+3.5,top-.5,0x2f6ea8)
    for(let u=-7;u<=z-.5;u+=1.49)box('steel',u-.03,u+.03,front+.06,front+.12,f+3.5,top-.5,0xc9d2d6)
    for(let y=f+3.5;y<top-.4;y+=.65)box('steel',-7,z-.6,front+.06,front+.1,y-.025,y+.025,0xc9d2d6)
    box('base',-4,5.4,front,front+2.6,f+2.95,f+3.4,0xe6e8e7)
    for(const u of [-3.6,5])box('base',u-.3,u+.3,front+1.9,front+2.5,low,f+2.95,0xe6e8e7)
    box('base',a-.15,z+.15,0,front+.15,top,top+.25,row.roof)
  }else if(row.form==='shed'){
    for(let u=a+1.5;u<z;u+=3)if(Math.abs(u)>half+.6)box('light',u-1.3,u+1.3,front,front+.05,f+.4,f+3,0x86a0a6)
    for(let u=a;u<=z+.1;u+=3)box('steel',u-.06,u+.06,front,front+.12,f,top,0x9aa2a5)
    // A deep flat roof on posts in front of the doors.
    box('base',a-1.2,z+1.2,-.2,front+5.6,top,top+.34,row.roof)
    for(let u=a+1;u<=z;u+=(long-2)/5)box('steel',u-.16,u+.16,front+4.6,front+4.92,base,top,0x9da2a4)
  }else{
    // A glass hall under one long bow, louvred at one end (25740, 26021).
    const n=14,at=(k:number)=>a-3+(long+6)*k/n,bow=(k:number)=>top+5.4*Math.sin(Math.PI*(.12+.76*k/n))
    const p=(k:number,v:number,h=0)=>b.coord(d+at(k),q(v),bow(k)+h)
    for(let k=0;k<n;k++){
      b.quad('base',p(k,-.6,.5),p(k+1,-.6,.5),p(k+1,front+6,.5),p(k,front+6,.5),0x9b958b)
      b.quad('base',p(k,-.6),p(k+1,-.6),p(k+1,front+6),p(k,front+6),0xa78c6c)
      for(const v of [-.6,front+6])b.quad('base',p(k,v),p(k+1,v),p(k+1,v,.5),p(k,v,.5),0x776d61)
      const u=Math.max(a,at(k)),w=Math.min(z,at(k+1)),h=Math.min(bow(k),bow(k+1))
      if(w>u)for(const [v,o] of [[.2,.35],[front-.35,front]])box('light',u,w,v,o,top,h+.12,0x7fb0b0)
    }
    for(let u=a;u<=z+.1;u+=long/20)box('steel',u-.06,u+.06,front,front+.14,base,top,0xa9b1b2)
    for(let y=f+1.2;y<top;y+=2)box('steel',a,z,front,front+.1,y-.05,y+.05,0xa9b1b2)
    for(let y=low+.4;y<top;y+=.42)box('steel',z-15,z,front+.14,front+.26,y,y+.16,0x5d5e5d)
    // Flat porch on leaning struts.
    box('base',a+4,z-18,front,front+8,low+4,low+4.4,0x8a7b69)
    for(let u=a+7;u<z-19;u+=7)for(const o of [-1,1])
      b.rod('steel',b.coord(d+u,q(front+5.5),low-.3),b.coord(d+u+o*2.4,q(front+5.5),low+4),.13,0xb4b6b4)
    box('light',a+8,z-22,front+.02,front+.09,low,low+3.1,0x31434a)
  }
  if(row.form!=='arch'){
    box('light',-half,half,front,front+.04,f,head,0x4d6468)
    for(let i=0;i<=4;i++)box('steel',-half+doorWidth*i/4-.04,-half+doorWidth*i/4+.04,front,front+.1,f,head,0xc9cdcd)
    box('granite',-half-1.4,half+1.4,front,front+2,base,f,row.floor)
    steps(front+2,half+1.4,low)
  }
  if(exterior){
    // At Sindap the name runs along the front of the porch.
    const arch=row.form==='arch',tile=row.form==='tile',w=arch?11:tile?2.2:5.2,u=arch?z-7.5:tile?.7:0,y=arch?top-1.8:tile?f+3.175:top-.6
    b.face(exterior,d+u,q(front+(arch?.32:tile?2.62:.12)),y,w,w/5,s*HALF)
  }
}

/** The glass footbridge of Sindap between the stairs of its two platforms
 * (photographs 138, 23389, 26599). `mids` are the middles of the flights, which
 * end at `d` on the floor `y`. Its depth along the track is an estimate. */
export function footbridge(b:Batch,d:number,mids:readonly number[],f:number,y:number){
  const lo=Math.min(...mids)-1.5,hi=Math.max(...mids)+1.5,x=(lo+hi)/2,span=hi-lo,deep=3.6,mid=d+deep/2,top=y+2.5
  const steel=0xb4bbbd,pane=0x9fc4c9,blue=0x4fc3e6
  b.box('cement',mid,x,y-.22,span,.44,deep,0xa3a7a7)
  b.box('granite',mid,x,y-.005,span,.01,deep,0x85888a)
  const wall=(at:number,from:number,to:number)=>{
    if(to-from<.05)return
    b.box('glass',at,(from+to)/2,y+1.2,to-from,2.3,.04,pane)
    const n=Math.max(1,Math.round((to-from)/1.5))
    for(let i=0;i<=n;i++)b.box('steel',at,from+(to-from)*i/n,y+1.25,.09,2.5,.1,steel)
    for(const h of [.06,1.05,2.44])b.box('steel',at,(from+to)/2,y+h,to-from,.08,.09,steel)
  }
  // Open towards the stairs.
  let from=lo
  for(const q of [...mids].sort((p,q)=>p-q)){wall(d+.05,from,q-1.12);from=q+1.12}
  wall(d+.05,from,hi);wall(d+deep-.05,lo,hi)
  for(const q of [lo,hi]){
    b.box('glass',mid,q,y+1.2,.04,2.3,deep-.1,pane)
    for(const h of [.06,1.05,2.44])b.box('steel',mid,q,y+h,.09,.08,deep,steel)
  }
  // Ridged roof of grey sheet with blue panes.
  for(const s of [-1,1]){
    const eave=mid+s*(deep/2+.25)
    for(let i=0,n=Math.round(span/1.6);i<n;i++){
      const p=lo+span*i/n,q=lo+span*(i+1)/n
      b.quad(i%3===1?'glass':'base',b.coord(eave,p,top),b.coord(eave,q,top),b.coord(mid,q,top+.75),b.coord(mid,p,top+.75),i%3===1?blue:0x6a7073)
    }
  }
  for(const q of mids){
    for(const s of [-.95,.95])b.box('steel',mid+.5,q+s,(f+y-.44)/2,.34,y-.44-f,.34,0xd8dcdb)
    // Glazed sides and roof over the upper part of the flight.
    const run=9,slope=(y-f)/14.4,low=y-slope*run
    for(const s of [-1.2,1.2]){
      b.quad('glass',b.coord(d-run,q+s,low+.3),b.coord(d,q+s,y+.3),b.coord(d,q+s,top),b.coord(d-run,q+s,low+2.5),pane)
      for(const h of [.3,2.5])b.rod('steel',b.coord(d-run,q+s,low+h),b.coord(d,q+s,y+h),.05,steel)
      for(let i=0;i<=6;i++){const t=i/6;b.box('steel',d-run*(1-t),q+s,low+slope*run*t+1.4,.07,2.2,.07,steel)}
    }
    b.quad('glass',b.coord(d-run,q-1.3,low+2.52),b.coord(d-run,q+1.3,low+2.52),b.coord(d,q+1.3,top+.02),b.coord(d,q-1.3,top+.02),blue)
  }
}

/** Seoul Station of the Gyeongui line: no stairs either. Beyond the end of the
 * platform a glass screen and a row of fare gates lead into the building
 * (photographs 19678, 26708, 28688). `out` points away from Sinchon. */
export function terminalGate(c:Course,st:Platform):{d:number,out:number}|undefined{
  if(c.line.code!=='KcS'||st.stop.code!=='P313')return
  const next=c.stations.find(o=>o.stop.code==='P314')
  if(!next)return
  const out=next.d>st.d?-1:1
  return {d:st.d+out*st.half,out}
}
export const terminalRun=6.8
/** The gate room between the two tracks. Its length and height are estimates. */
export function terminalRoom(b:Batch,end:number,out:number,left:number,right:number,f:number,exit:string){
  // Clear of the trains, which stop beside the end of the island.
  const x=(left+right)/2,half=Math.min(4.2,(right-left)/2-.5),head=f+3
  const box=(key:string,u:number,v:number,q:number,w:number,low:number,high:number,color:number)=>
    b.box(key,end+out*(u+v)/2,x+q,(low+high)/2,w,high-low,Math.abs(v-u),color)
  const wide=2*half
  box('cement',0,terminalRun,0,wide,-1.3,f-.14,0x9b9c98)
  box('granite',.08,terminalRun,0,wide,f-.14,f,0xb7b4ad)
  box('base',.1,terminalRun,0,wide+.3,head,head+.3,0xd9dad7)
  for(const s of [-1,1]){
    box('base',.1,terminalRun,s*(half-.06),.12,f,head,0xd6d4cc)
    for(const u of [2,4.8])box('lamp',u-.14,u+.14,s*half*.45,1.3,head-.03,head,0xf6f3e8)
  }
  // Glass screen towards the platform with a gap of three metres.
  for(const s of [-1,1]){
    box('glass',.12,.17,s*(half+1.5)/2,half-1.5,f+.1,f+2.3,0xa9bcc0)
    for(const q of [1.5,(half+1.5)/2,half-.1])box('steel',.09,.2,s*q,.07,f,head,0xa7adb0)
  }
  box('base',.1,.19,0,wide,f+2.3,head,0xdfe1e0)
  box('base',.02,.1,0,3.6,f+2.38,f+2.86,0x1d4f91)
  b.face(exit,end+out*.012,x,f+2.62,3.4,.42,out>0?Math.PI:0)
  const n=Math.floor((wide-1)/1.08)
  for(let i=0;i<=n;i++){
    const q=(i-n/2)*1.08
    box('steel',2.7,4.1,q,.2,f,f+.98,0xc3c7c8)
    box('rubber',2.82,3.98,q,.17,f+.98,f+1,0x24303a)
    box('paint',2.68,2.7,q,.2,f+.3,f+.95,0x2a5ba6)
  }
  // Doors to the hall of the building, lit from behind.
  box('light',terminalRun-.05,terminalRun,0,wide,f,head,0xd6dfdf)
  for(let i=0;i<=6;i++)box('steel',terminalRun-.14,terminalRun-.05,(i/6-.5)*(wide-.2),.08,f,head,0x8d9598)
  box('steel',terminalRun-.14,terminalRun-.05,0,wide,f+2.2,f+2.3,0x8d9598)
}
