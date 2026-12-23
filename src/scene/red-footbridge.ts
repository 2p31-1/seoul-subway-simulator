import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {vergeLand} from './verge.ts'

/**
 * The red arched footbridge over the end of the cutting before Wondang.
 * A cab video (8:12) shows two shallow red ribs over a slim deck, just past
 * the retaining walls. https://www.youtube.com/watch?v=yHWBW80aEOk
 * The place comes from the running time of the video. Height, span, rise and
 * the ramps at both ends are estimates.
 */
const beyond=2235,half=17,rise=3.3,width=3.2,under=8.5,red=0xb23a34
export function footbridgeAt(c:Course){
  if(c.line.code!=='K3')return
  const st=c.stations.find(s=>s.stop.code==='315')
  return st&&st.d+c.dir*beyond
}
export function redFootbridge(b:Batch,a:number,z:number,mid:number){
  const c=b.course,d=footbridgeAt(c)
  if(d===undefined||d<a||d>=z)return
  const land=vergeLand.get(c),frame=c.frame(d),deck=under+.62
  const x=(u:number)=>mid+u
  b.box('cement',d,mid,deck-.09,half*2,.18,width-.3,0xb9b7b0)
  const bays=12,arch=(t:number)=>deck+rise*(1-t*t)
  for(const o of [-1,1]){
    const e=d+o*width/2
    b.box('paint',e,mid,under+.31,half*2,.62,.22,red)
    for(let i=0;i<bays;i++){
      const [t,u]=[i,i+1].map(n=>n/bays*2-1)
      b.rod('paint',b.coord(e,x(t*half),arch(t)),b.coord(e,x(u*half),arch(u)),.17,red,.3)
      if(i)b.rod('steel',b.coord(e,x(t*half),deck),b.coord(e,x(t*half),arch(t)),.03,0xc9c5bf)
    }
    for(const h of [.55,1.1])b.rod('steel',b.coord(e,x(-half),deck+h),b.coord(e,x(half),deck+h),.03,0xc9c5bf)
  }
  for(const t of [-.34,0,.34])b.rod('paint',b.coord(d-width/2,x(t*half),arch(t)),b.coord(d+width/2,x(t*half),arch(t)),.1,red)
  // Piers under both ends and ramps that turn away along the railway.
  for(const s of [-1,1]){
    const at=x(s*(half-.7)),p=b.coord(d,at,0)
    const foot=land?.ground?land.ground(p.x,p.z)-frame.y:-1
    b.box('cement',d,at,(under+foot-1)/2,1.2,under-foot+1,width,0xc4c1b8)
    const drop=deck-foot,length=Math.max(4,Math.min(34,drop*3)),q=x(s*(half+width/2))
    b.box('cement',d,q,deck-.12,width,.24,width,0xb9b7b0)
    for(const [from,to] of [[0,.5],[.5,1]]){
      const u=d+c.dir*(width/2+length*from),v=d+c.dir*(width/2+length*to)
      const hu=deck-drop*from,hv=deck-drop*to
      b.quad('cement',b.coord(u,q-width/2,hu),b.coord(v,q-width/2,hv),b.coord(v,q+width/2,hv),b.coord(u,q+width/2,hu),0xb9b7b0,2)
      for(const o of [-1,1]){
        b.rod('paint',b.coord(u,q+o*width/2,hu-.12),b.coord(v,q+o*width/2,hv-.12),.12,red,.1)
        b.rod('steel',b.coord(u,q+o*width/2,hu+1.05),b.coord(v,q+o*width/2,hv+1.05),.03,0xc9c5bf)
      }
      if(from)b.box('cement',u,q,(hu+foot-1)/2,.5,hu-foot+.7,.5,0xc4c1b8)
    }
  }
}
