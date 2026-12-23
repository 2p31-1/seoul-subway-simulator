import type {Batch} from '../geometry.ts'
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
    // Uncheon (#19318, #33353): clear panes between thin dark posts.
    kerb(b,x,s,a,z,f)
    const q=x-s*.1
    b.sweep('glass',a,z,[[q,f+.18],[q,f+1.24]],0xb9cbc9)
    posts(a,z,1.5,p=>b.box('steel',p+.03,q,f+.7,.05,1.22,.05,0x55595d))
    rail(b,q+s*.02,s,a,z,f+1.26,.035,.04,0x6d7276)
    return true
  }
  return false
}
