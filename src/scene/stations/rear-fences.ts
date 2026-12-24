import type {Batch} from '../geometry.ts'
import {crossSection} from '../wayside.ts'
import {bound} from './platform-backs.ts'

// Rear edges of four platforms north of Seoul where photographs show more
// than the plain rail. Heights are read against the 1.9 m doors of the train
// and the 2.4 m boards, colours from the same photographs. `x` is the outer
// edge and `s` points away from the track.
function posts(a:number,z:number,bay:number,draw:(from:number,to:number)=>void){
  const n=Math.max(1,Math.round((z-a)/bay)),pitch=(z-a)/n
  for(let i=0;i<n;i++)draw(a+i*pitch,a+(i+1)*pitch)
}
function kerb(b:Batch,x:number,s:number,a:number,z:number,f:number){
  b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.1],[x-s*.2,f+.1],[x-s*.2,f]],0x9b9c98,2)
}
function rail(b:Batch,x:number,s:number,a:number,z:number,y:number,h:number,w:number,colour:number){
  b.sweep('steel',a,z,[[x,y-h/2],[x-s*w,y-h/2],[x-s*w,y+h/2],[x,y+h/2],[x,y-h/2]],colour)
}
/** An upright flat bar seen from both sides. */
function bar(b:Batch,d:number,x:number,low:number,high:number,wide:number,colour:number){
  const w=wide/2
  b.quad('steel',b.coord(d-w,x,low),b.coord(d+w,x,low),b.coord(d+w,x,high),b.coord(d-w,x,high),colour)
}

/** True when the station has its own rear fence. */
export function rearFence(b:Batch,id:string,x:number,s:number,a:number,z:number,f:number){
  if(id==='K337'){
    // Imjingang (#2101, #29546): dark brown boards with narrow gaps between
    // taller capped posts, on both platforms.
    const wood=0x44352d,frame=0x2d2725,q=x-s*.09
    kerb(b,x,s,a,z,f)
    for(const h of [.32,1.3])rail(b,q+s*.03,s,a,z,f+h,.07,.05,frame)
    posts(a,z,2,(p,r)=>{
      b.box('steel',p+.05,q,f+.86,.09,1.56,.09,frame)
      b.box('steel',p+.05,q,f+1.67,.13,.05,.13,frame)
      const n=12
      for(let i=0;i<n;i++)bar(b,p+.05+(i+.5)*(r-p)/n,q-s*.03,f+.18,f+1.46,.11,wood)
    })
    return true
  }
  if(id==='K338'&&bound(b.course,(a+z)/2,x)===-1){
    // Dorasan platform 1 (#2102): black iron bars, a lattice of squares in the
    // upper part of every other bay, and pale stakes behind them.
    const iron=0x24262a,q=x-s*.09
    kerb(b,x,s,a,z,f)
    for(const h of [.2,1.02,1.42])rail(b,q+s*.02,s,a,z,f+h,.045,.04,iron)
    b.sweep('base',a,z,[[x+s*.5,-1.3],[x+s*.5,f+1.12]],0xb7a284)
    posts(a,z,2,(p,r)=>{
      b.box('steel',p+.04,q,f+.8,.08,1.42,.08,iron)
      const n=14,w=(r-p)/n
      for(let i=1;i<n;i++)bar(b,p+.04+i*w,q,f+.2,f+1.02,.022,iron)
      // The lattice: two nested squares joined to the rails.
      const m=(p+r)/2+.04
      for(const [u,h] of [[.62,.13],[.3,.06]]){
        for(const o of [-1,1]){
          bar(b,m+o*u,q,f+1.22-h,f+1.22+h,.022,iron)
          b.quad('steel',b.coord(m-u,q,f+1.21+o*h),b.coord(m+u,q,f+1.21+o*h),b.coord(m+u,q,f+1.23+o*h),b.coord(m-u,q,f+1.23+o*h),iron)
        }
      }
      for(const o of [-.92,-.62,-.3,.3,.62,.92])bar(b,m+o*(r-p)/2,q,f+1.02,f+1.42,.022,iron)
      for(let i=0;i<8;i++)bar(b,p+(i+.5)*(r-p)/8,x+s*.48,f-.2,f+1.2,.03,0x8a7558)
    })
    return true
  }
  if(id==='K316'&&bound(b.course,(a+z)/2,x)===-1){
    // Digital Media City platform 4 (#24824): a tall screen of perforated
    // grey sheets in two tiers.
    const frame=0x9ba3a6,q=x-s*.1
    kerb(b,x,s,a,z,f)
    b.sweep('glass',a,z,[[q,f+.16],[q,f+2.16]],0x8a9296)
    for(const h of [.18,1.16,2.16])rail(b,q+s*.03,s,a,z,f+h,.06,.06,frame)
    posts(a,z,1.3,p=>b.box('steel',p+.03,q,f+1.13,.07,2.1,.06,frame))
    return true
  }
  if(id==='K336'){
    // Uncheon (#19318, #33353): clear panes between thin dark posts, broken
    // where the brick station building closes the platform.
    const c=b.course,at=crossSection(c,-18392.8,-34849.2,(a+z)/2).d
    const panes=(from:number,to:number)=>{
      if(to-from<1)return
      const q=x-s*.1
      b.sweep('glass',from,to,[[q,f+.18],[q,f+1.24]],0xb9cbc9)
      posts(from,to,1.5,p=>b.box('steel',p+.03,q,f+.7,.05,1.22,.05,0x55595d))
      rail(b,q+s*.02,s,from,to,f+1.26,.035,.04,0x6d7276)
    }
    kerb(b,x,s,a,z,f)
    panes(a,at-18);panes(at+18,z)
    uncheonGates(b,at,x,s,f)
    return true
  }
  return false
}

/** Rear of Uncheon station building (#19318, #31407): a brick wall along the
    platform and, between its two halves, the room of the ticket gates on the
    level of the platform. Lengths follow the map, the rest is read off the
    photographs. */
function uncheonGates(b:Batch,at:number,x:number,s:number,f:number){
  const dir=b.course.dir,brick=0xc79d63,course=0xb58a52,top=f+2.85
  // `u` runs the same way as in the building, whichever way the train goes.
  const along=(u:number)=>at+dir*u
  const box=(key:string,u:number,v:number,y:number,w:number,deep:number,h:number,color:number)=>b.box(key,along(u),x+s*v,y,deep,h,w,color)
  for(const [from,to] of [[-18,-6],[6.5,18]] as const){
    const u=(from+to)/2,w=to-from
    box('base',u,.1,(f+top)/2-.6,w,.24,top-f+1.2,brick)
    for(let y=f+.3;y<top-.1;y+=.3)box('base',u,-.03,y,w,.03,.03,course)
    box('base',u,.1,top+.05,w+.1,.34,.1,0xd8d3c8)
  }
  box('paint',-7.4,-.05,f+1.05,.95,.06,2.1,0x43464a)
  // The room: floor, far wall, ceiling and the deep grey edge of its roof.
  const mid=.25,w=12.5,deep=3.3
  box('base',mid,deep/2,f-.08,w,deep,.16,0x8f9192)
  box('base',mid,deep,f+1.3,w,.12,2.6,0xc9cac6)
  box('base',mid,deep/2,f+2.66,w,deep,.12,0xb9bab8)
  box('steel',mid,-.25,f+2.95,w+1.4,.9,.32,0x8d9296)
  for(const u of [-5.7,-1.9,2.3,6.2])box('steel',u,.12,f+1.35,.18,.18,2.7,0xb4babd)
  // Five gates with blue rims and the wide one at the end.
  for(const u of [-3.6,-2.55,-1.5,-.45,.6,2]){
    box('steel',u,1.5,f+.5,.2,1.5,1,0xb4b8ba)
    box('paint',u,1.5,f+1.02,.24,1.54,.05,0x2c4a9a)
    box('paint',u,.74,f+.62,.16,.03,.5,0x22262b)
  }
  for(let i=0;i<5;i++){
    const u=[-3.075,-2.025,-.975,.075,1.3][i],w=i===4?1.1:.7
    box('paint',u,1.6,f+.68,w,.05,.36,0x2a2d31)
  }
  // Rail closing the rest of the opening, and two ticket machines.
  for(const y of [.35,1.02])box('steel',4.2,.9,f+y,4.2,.05,.05,0xb9bdbf)
  for(let u=2.2;u<=6.3;u+=.51)box('steel',u,.9,f+.52,.035,.035,1,0xb9bdbf)
  for(const u of [4,5.1]){
    box('paint',u,deep-.4,f+.95,.85,.6,1.9,0x3c4650)
    box('paint',u,deep-.72,f+1.3,.55,.04,.42,0x9fc4d6)
  }
  // Dark board over the gates with its teal ends.
  box('paint',-1,.5,f+2.3,4.2,.14,.46,0x2a2e36)
  for(const u of [-2.7,.7])box('paint',u,.42,f+2.38,.6,.03,.16,0x2f9f94)
}
