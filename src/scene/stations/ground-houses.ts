import type {Course,Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {vergeLand} from '../verge.ts'
import {crossSection} from '../wayside.ts'
import {finishPitch,tactileTint} from '../platform-finish.ts'

/** Polished grey stone, and a guide strip of ribbed yellow slabs. */
const paved=(b:Batch,u:number,w:number,left:number,right:number,y:number,color:number)=>
  b.sweep('paving',Math.min(u,w),Math.max(u,w),[[Math.min(left,right),y],[Math.max(left,right),y]],color,finishPitch.paving,1.55)

// Sindap on the Seongsu branch has its ticket hall beside the platform to
// Sinseol-dong, on the same level (photographs 23383, 23385, 23387, 28291). The
// other platform is reached by a glass footbridge. The side and the place
// follow the OpenStreetMap footprint in `site`. Sizes are read off doors and
// are estimates.
const house={/** World point on the axis of the door. */x:6127,z:-417.8,long:23,deep:13,high:6.6,wall:0xe3e5e4,floor:0xa4a7a8,roof:0xd5d8d8,site:'6124 -425'}
export const groundStation=(line:string,code:string)=>line==='K2S'&&code==='211-2'
/** The footprint drawn here instead of with the generic town. */
export const groundSite=(line:string,x:number,z:number)=>line==='K2S'&&house.site===x+' '+z

const doorWidth=5.2
/** How far the floor goes on behind the platform edge. */
const room=6.4
export type Gate={d:number,/** Side of the tracks with the house. */town:number,/** Half the length of the house. */half:number,bridge?:boolean}
export function groundGate(c:Course,st:Platform):Gate|undefined{
  if(!groundStation(c.line.code,st.stop.code))return
  const {d,q}=crossSection(c,house.x,house.z,st.d)
  return {d,town:q>gapAt(c,d)/2?1:-1,half:house.long/2}
}
/** From just inside the platform to the middle of the hall behind it. */
export const groundWay=room-1.6

/** The house beside one platform, whose outer edge lies at `edge`. */
export function groundHouse(b:Batch,st:Platform,edge:number,s:number,f:number,exterior?:string){
  const c=b.course,gate=groundGate(c,st)
  if(!gate||s!==gate.town)return
  const {d}=gate,q=(v:number)=>edge+s*v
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
  const {long,deep,wall}=house,a=-long/2,z=long/2,low=under(deep+3),base=low-.6,head=f+2.75,top=f+house.high
  // Mass of the house around the room behind the door.
  box('base',a,z,.12,deep,base,f-.14,0xa8a59d)
  box('base',-half,half,0,room,f-.14,f-.006,house.floor)
  paved(b,d-half,d+half,q(0),q(room),f,house.floor)
  b.sweep('ribs',d-.15,d+.15,[[Math.min(q(.3),q(room-.2)),f+.006],[Math.max(q(.3),q(room-.2)),f+.006]],tactileTint,.3)
  for(const [u,w,y] of [[a,-half,f-.14],[half,z,f-.14],[-half,half,head+.12]])box('base',u,w,.12,deep,y,top,wall)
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
    box('paint',u-.104,u+.104,1.5,1.56,f+.55,f+.9,0x3f9a63)
  }
  // Face to the square, doors and steps.
  const front=deep
  // White panels below, a wide blue window above the doors.
  for(let u=a+1.9;u<z;u+=1.9)box('paint',u-.012,u+.012,front,front+.012,low,top,0xb4b9b9)
  for(let y=low+1.2;y<top;y+=1.2)box('paint',a,z,front,front+.012,y-.012,y+.012,0xb4b9b9)
  box('light',-7,z-.6,front+.01,front+.06,f+3.5,top-.5,0x2f6ea8)
  for(let u=-7;u<=z-.5;u+=1.49)box('steel',u-.03,u+.03,front+.06,front+.12,f+3.5,top-.5,0xc9d2d6)
  for(let y=f+3.5;y<top-.4;y+=.65)box('steel',-7,z-.6,front+.06,front+.1,y-.025,y+.025,0xc9d2d6)
  box('base',-4,5.4,front,front+2.6,f+2.95,f+3.4,0xe6e8e7)
  for(const u of [-3.6,5])box('base',u-.3,u+.3,front+1.9,front+2.5,low,f+2.95,0xe6e8e7)
  box('base',a-.15,z+.15,0,front+.15,top,top+.25,house.roof)
  box('light',-half,half,front,front+.04,f,head,0x4d6468)
  for(let i=0;i<=4;i++)box('steel',-half+doorWidth*i/4-.04,-half+doorWidth*i/4+.04,front,front+.1,f,head,0xc9cdcd)
  box('granite',-half-1.4,half+1.4,front,front+2,base,f,house.floor)
  steps(front+2,half+1.4,low)
  // The name runs along the front of the porch.
  if(exterior)b.face(exterior,d+.7,q(front+2.62),f+3.175,2.2,.44,s*HALF)
}

/** The glass footbridge of Sindap between the stairs of its two platforms
 * (photographs 138, 23389, 26599). `mids` are the middles of the flights, which
 * end at `d` on the floor `y`. Its depth along the track is an estimate. */
export function footbridge(b:Batch,d:number,mids:readonly number[],f:number,y:number){
  const lo=Math.min(...mids)-1.5,hi=Math.max(...mids)+1.5,x=(lo+hi)/2,span=hi-lo,deep=3.6,mid=d+deep/2,top=y+2.5
  const steel=0xb4bbbd,pane=0x9fc4c9,blue=0x4fc3e6
  b.box('cement',mid,x,y-.22,span,.44,deep,0xa3a7a7)
  paved(b,d,d+deep,lo,hi,y+.002,house.floor)
  b.sweep('ribs',mid-.15,mid+.15,[[lo+.4,y+.008],[hi-.4,y+.008]],tactileTint,.3)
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
      b.quad(i%3===1?'dangsan-skylight':'base',b.coord(eave,p,top),b.coord(eave,q,top),b.coord(mid,q,top+.75),b.coord(mid,p,top+.75),i%3===1?blue:0x6a7073)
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
  box('base',.08,terminalRun,0,wide,f-.14,f-.006,0xb7b4ad)
  paved(b,end+out*.08,end+out*terminalRun,x-half,x+half,f,0xb2b3b2)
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
