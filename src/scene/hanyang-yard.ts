import type {Course,Platform} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import type {Batch} from './geometry.ts'
import {gapAt,sidingAt} from './way.ts'

// Hanyang Univ. at Ansan, local chainage increasing towards Jungang.
// OSM 833822498 / 833822500 are the two outside loops. 833822499 is
// the short yard spur beyond the western ladder. Keep the mapped switch
// limits but register the offsets to the game's direction-specific roads.
type Side=-1|1
const left=[-214.4,-164.5,196,246.5]
const right=[-238.5,-175,191,249]
const spur=[285.5,342,378.2,394]
const extent=(t:number,[a,b,c,d]:number[])=>smoothstep(a,b,t)*(1-smoothstep(c,d,t))
const road=(t:number,side:number)=>4.05*extent(t,side<0?left:right)
const route=(c:Course)=>c.line.code==='K4'||c.line.code==='Kd'

/** Outermost of the four station roads on the left of the course. Line 4
 * runs between the islands, Suin-Bundang trains on their outer faces. */
export const hanyangOuter=(c:Course,d:number)=>Math.min(0,sidingAt(c,d))

export function hanyangSide(c:Course,d:number,side:Side){
  if(!route(c))return 0
  const st=c.nearest(d)
  if(st.stop.name!=='한대앞')return 0
  const t=(d-st.d)*c.dir
  return road(t,side*c.dir)+(side*c.dir<0?6.8*extent(t,spur):0)
}

// The generic overlay contains the actual four through roads as well.
// Their returns (700350356, 833822496, 833822501 and 226702979) merge at
// 373–374 m. The simulator closes the ladder earlier. Suppress the raw
// copies inside this fan so they cannot reappear as isolated wall stubs.
const along=(x:number,z:number)=>-.61171*(x+10996.5)-.79108*(z-28445.2)
type Lead={row:number[],y:number,h:number}
// A lead replaces the mapped segment. Null removes a duplicate and
// undefined leaves the generic surface railway unchanged.
export function hanyangOverlay(c:Course,row:number[],level:(x:number,z:number)=>number):Lead|null|undefined{
  if(!route(c))return
  const [x,z,u,v]=row,a=(x+u)/2,b=(z+v)/2
  const t=along(a,b),q=.79108*(a+10996.5)-.61171*(b-28445.2)
  if(t< -970||t>382)return
  // In the Suin course the two long returns run right back to the
  // tunnel mouths (OSM 833822495/700350356). The Ansan tracks become
  // bridges at -490 m and are absent from the generic surface data.
  if(c.line.code==='Kd'&&t< -650){
    if(Math.abs(q-.39*(t+650))<46)return null
    return
  }
  if(Math.abs(q)>24)return
  if(c.line.code==='Kd')return null
  // Keep the distinct Suin approaches visible from Line 4. Ease them
  // onto the station's outer roads before the loop switches. The local
  // frame differs by direction, so interpolate plan and height separately.
  const toe=q< -3?left[0]:q>13?right[0]:undefined
  if(toe!==undefined&&t>=-570&&t<toe){
    const station=c.stations.find(s=>s.stop.name==='한대앞')
    if(!station)return
    const point=(x:number,z:number)=>{
      const s=along(x,z),d=station.d+s*c.dir,p=c.frame(d)
      const outer=hanyangOuter(c,d),offset=(q*c.dir<0?outer:gapAt(c,d)-outer)*c.layoutSign(d)
      const f=smoothstep(-550,toe,s)
      return [mix(x,p.x-p.dz*offset,f),mix(z,p.z+p.dx*offset,f),
        mix(level(x,z),p.y-.593,smoothstep(-550,-310,s))]
    }
    const [ax,az,y]=point(x,z),[bx,bz,h]=point(u,v)
    return {row:[ax,az,bx,bz],y,h}
  }
  if(t>=-245)return null
}

export function hanyangYard(b:Batch,st:Platform){
  const c=b.course
  if(!route(c)||st.stop.name!=='한대앞')return
  for(const limits of [left,right,spur]){
    const side:Side=limits===right?c.dir:c.dir===1?-1:1
    const at=(t:number)=>st.d+c.dir*t
    const start=at(limits[0]),end=at(limits===spur?limits[2]:limits[3])
    const a=Math.min(start,end),z=Math.max(start,end)
    const axis=(d:number)=>(side<0?hanyangOuter(c,d):gapAt(c,d)-hanyangOuter(c,d))+side*hanyangSide(c,d,side)
    // Continue onto the common railhead at each toe. Leave the sleepers
    // to the through road where the two track beds still overlap.
    b.sweep('stone',a,z,[[-1.98,-.56],[-1.49,-.254],[1.49,-.254],[1.98,-.56]],0xada192,1.6,1.25,axis)
    for(const s of [-1,1]){
      const q=s*.751
      b.sweep('steel',a,z,[[q-.044,-.18],[q-.033,-.014],[q+.033,-.014],[q+.044,-.18]],0x77503a,1,1,axis)
      b.sweep('chrome',a,z,[[q-.034,-.014],[q-.034,0],[q+.034,0],[q+.034,-.014]],0xc8c4b9,1,1,axis)
    }
    for(let d=Math.ceil(a/.625)*.625;d<z;d+=.625){
      const shift=hanyangSide(c,d,side)
      if(shift<.18)continue
      const width=Math.min(2.46,shift)
      b.box('sleeper',d,axis(d)+side*(2.46-width)/2,-.216,width,.122,.23,0x948e83)
    }
    if(limits===spur){
      b.box('steel',end,axis(end),.49,2.1,1.04,.29,0x594a3b)
      b.box('paint',end,axis(end),.87,2.28,.24,.34,0xc34e2f)
      continue
    }
    const h=c.line.train.wire
    for(const y of [h,h+.82])b.sweep('steel',a,z,
      [[-.018,y-.018],[-.018,y+.018],[.018,y+.018],[.018,y-.018]],0x463f38,1,1.5,axis)
    for(let d=a+2;d<z;d+=5)b.box('steel',d,axis(d),h+.41,.027,.82,.027,0x554d40)
  }
}
