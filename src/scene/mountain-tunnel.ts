import type {Course} from '../course.ts'
import {random,type Batch,type ProfilePoint} from './geometry.ts'
import {smoothstep,mix} from '../lines.ts'
import {vergeLand} from './verge.ts'
import {tree} from './seoul-facades.ts'

// KORAIL cab views xd6NO3G6Lh8 and y1SC3C0GhiI. These are scenery profiles
// inferred from the footage, not surveyed dimensions of individual bores.
export function mountainSection(c:Course,d:number){
  const segment=c.before(d)
  const pair=[segment.stop,c.stations[segment.index+1].stop]
  const code=c.line.code
  if(code==='K3'){
    const bore=hillBore(c)
    return !!bore&&d>=bore[0]&&d<bore[1]
  }
  if(code.startsWith('K1'))return pair.some(s=>s.name==='청산')
  if(code.startsWith('Kf'))return pair.every(s=>/^P1[23]\d$/.test(s.code))
  if(code.startsWith('Kc'))return pair.every(s=>/^K1[2-9]\d$/.test(s.code)&&Number(s.code.slice(1))>=122)
  if(code==='Kh')return pair.every(s=>!['판교','성남'].includes(s.name))
  return code==='K4'&&pair.some(s=>s.name==='대야미'||s.name==='반월')
}

// One horseshoe mouth takes both roads into the hill between Wondang and
// Wonheung (yHWBW80aEOk 10:21, frame 54616). The video stops at the mouth. The
// vault is assumed to run on until the cover thins out before Wonheung.
export function hillBore(c:Course):[number,number]|undefined{
  const p=c.line.code==='K3'&&c.stations.find(s=>s.stop.code==='316')
  if(!p)return
  const way=c.stations.some(s=>s.stop.code==='317'&&s.d<p.d)?-1:1
  return [p.d+way*600,p.d+way*2350].sort((a,b)=>a-b) as [number,number]
}

const spring=2.12,rise=5.03,edge=3.45
const joints=28
export function vaultPoint(gap:number,i:number){
  const theta=i*Math.PI/joints
  return {x:gap/2-(edge+gap/2)*Math.cos(theta),y:spring+rise*Math.sin(theta)}
}

// The shifted springlines follow the two running roads even where their
// spacing changes. A single shared crown avoids seams between mesh batches.
export function mountainLining(b:Batch,a:number,z:number,gap:(d:number)=>number){
  const light=(d:number)=>.67+.11*Math.cos(d*.23)+.18*Math.cos(d*Math.PI/20)
  const profile:ProfilePoint[]=[[-edge,-.4,.44]]
  for(let i=0;i<=joints;i++){
    const {x,y}=vaultPoint(0,i)
    profile.push([x,y,.77+.23*Math.cos(i*.42)])
  }
  profile.push([edge,-.4,.42])
  const center=(d:number)=>gap(d)/2,width=(d:number)=>1+center(d)/edge
  b.sweep('liner',a,z,profile,0xafa99c,3.3,2.1,center,light,false,width)
  b.sweep('bed',a,z,[[-edge,-.38],[edge,-.38]],0x494747,2.3,2.1,center,undefined,false,width)
  for(let i=Math.ceil(a/10);i*10<z;i++){
    const d=i*10,w=gap(d)
    for(let k=0;k<joints;k++){
      const p=vaultPoint(w,k),q=vaultPoint(w,k+1)
      b.rod('rubber',b.coord(d,p.x,p.y),b.coord(d,q.x,q.y),.012,0x433b35)
    }
  }
  for(const side of [-1,1]){
    const wall=(d:number)=>side<0?-edge:gap(d)+edge
    const x=-side
    b.sweep('cement',a,z,[[0,.17],[x*.87,.17],[x*.87,-.4]],0x908981,2,2.1,wall)
    b.sweep('paint',a,z,[[x*.72,.174],[x*.81,.174]],0xbdac7d,1,2.1,wall)
    for(const y of [.36,1.16,1.21,2.69]){
      b.sweep('rubber',a,z,[[x*.06,y],[x*.14,y],[x*.14,y+.039],[x*.06,y+.039]],0x403839,1,2.1,wall)
    }
    for(let i=Math.ceil(a/5);i*5<z;i++){
      const d=i*5
      b.box('steel',d,wall(d)+x*.066,1.15,.09,.27,.055,0x646459)
      if(i%8===(side===1?4:0)){
        b.box('steel',d,wall(d)+x*.13,1.56,.19,.22,1.72,0x444848)
        b.box('lamp',d,wall(d)+x*.235,1.56,.052,.103,1.49,0xd4edee)
        b.box('dim',d,wall(d)+x*.73,.215,.088,.074,.31,0xffd379)
      }
    }
  }
}

export function mountainPortal(b:Batch,d:number,gap:number,single:boolean){
  const into=b.course.tunnel(d+4)?1:-1
  const rng=random(Math.round(d*8))
  const mid=gap/2
  // Single-track cut on the northern extension uses the circular bore.
  const radius=single?3.06:edge+mid
  const cy=single?2.51:spring,ry=single?3.06:rise
  const pos=(i:number,r:number,t:number)=>{
    const theta=i*Math.PI/joints
    return b.coord(d+into*t,mid-(radius+r)*Math.cos(theta),cy+(ry+r)*Math.sin(theta))
  }
  // Flared concrete headwall and a rough, recessed earth face behind it.
  for(let i=0;i<joints;i++){
    const stone=(r:number,t:number,width:number,thickness:number,color:number)=>{
      b.rod('cement',pos(i,r,t),pos(i+1,r,t),width,color,thickness)
    }
    stone(.28,.08,.35,.95,i%3?0xbab4a8:0xc2beb1)
    stone(.55,.66,.44,.74,0x948f80)
  }
  const land=vergeLand.get(b.course)
  const ground=(at:number,x:number)=>{
    const p=b.coord(at,x,0)
    return land?.ground?land.ground(p.x,p.z)-p.y:-8
  }
  const at=(t:number)=>d+into*t
  const rim=radius+.55
  const portal=b.frame(d)
  const maseok=Math.hypot(portal.x-31167,portal.z+10131)<10
  // Maseok, eastern portal (37.65730, 127.33056). The road runs along
  // the north shoulder, while the opposite slope carries a wider wood.
  // https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/18/101432/223791
  // https://map.kakao.com/?panoid=1202946491&pan=105&map_attribute=ROADVIEW
  // Fit the cut to rendered terrain, including road grading. Nearby bores
  // meet midway if there isn't enough natural cover between the two mouths.
  const zones=b.course.track.zones
  const other=into>0?zones.find(([s,v])=>s>d+1&&!v):zones.findLast(([s,v])=>s<d-1&&v)
  const limit=Math.min(240,other?Math.abs(other[0]-d)/2+2:240)
  let end=Math.min(24,limit)
  while(end<limit&&[-rim,0,rim].some(x=>ground(at(end),mid+x)<cy+ry+8))
    end=Math.min(limit,end+6)
  const reach=Math.min(end+12,limit)
  const shoulders=[1.7,3.5,6,9,12,15,18,21,24,28,33,39]
  const profile:ProfilePoint[]=[]
  for(let i=0;i<=joints;i++){
    const angle=i*Math.PI/joints
    profile.push([mid-rim*Math.cos(angle),cy+(ry+.55)*Math.sin(angle)])
  }
  for(const offset of shoulders){
    profile.unshift([mid-rim-offset,cy-offset*.48])
    profile.push([mid+rim+offset,cy-offset*.48])
  }
  const underRoad=(s:number,x:number,width:number)=>{
    if(!land)return false
    const p=b.coord(s,x,0)
    return !land.plantingClear(p.x,p.z,width)
  }
  const slope=(s:number,x:number,lip:number)=>{
    const t=(s-d)*into,q=x-mid,side=Math.abs(q)-rim
    const floor=ground(s,x)-.65
    const width=18+17*smoothstep(1,29,t)+2*Math.sin(t*.18+q*.12)
    const rock=Math.sin(t*.28+q*.47)*.36+Math.cos(q*.37-t*.13)*.76
    const crest=cy+ry+1.7+6*smoothstep(3,48,t)+rock-.11*Math.abs(q)
    const top=mix(lip,crest,smoothstep(.5,14,t))
    const weight=1-smoothstep(0,width,side)
    // The lane at Maseok runs along an open field atop the bore. Grade
    // the last metres across the skew road, avoiding sawtooth shoulders
    // where a longitudinal grid would otherwise meet the edge obliquely.
    if(maseok&&t>12){
      const p=b.coord(s,x,0)
      const lane=Math.hypot(p.x-31118.5,Math.max(0,p.z+10069,-10138-p.z))
      if(lane<29){
        const bank=mix(floor,top,weight*smoothstep(7,29,lane))
        return side<=.001?Math.max(cy+ry+.55,bank):bank
      }
    }
    // Leave only the structural cover under a road over the bore
    // (Sinnae +900 to +1090 m). Keep the crest below its deck.
    const cover=t>5&&side<=8&&underRoad(s,x,17)?9:Infinity
    if(side<=.001)return Math.min(cover,top)
    if(!weight||side>3&&underRoad(s,x,6))return floor
    // Feather the last row well before the edge of the carriageway.
    const verge=side>6&&underRoad(s,x,13)?.42:1
    const blend=reach<limit?1-smoothstep(end,reach,t):1
    return mix(floor,Math.min(cover,top),weight*verge*blend)
  }
  // Root shrubs at actual mesh vertices. A smooth equation sampled
  // between vertices can be several metres above a steep cut triangle.
  const plant=(s:number,x:number,h:number)=>{
    const t=(s-d)*into,q=Math.abs(x-mid)
    if(q<rim&&rng()>.115)return
    if(rng()>.66||h<ground(s,x)+.55)return
    const p=b.coord(s,x,h-.17),w=3.8+rng()*3.5
    // Allow for the sunk base and maximum width of the crossed cards.
    if(q<rim+.66*w&&h<cy+ry+1.9)return
    if(land&&!land.plantingClear(p.x,p.z,w+1))return
    tree(b,p.x,p.y,p.z,3.1+rng()*(t<10?2.4:6.2),rng,w,true)
  }
  const surface=(a:number,z:number,points:ProfilePoint[],height:typeof slope,color:number,step:number)=>{
    b.sweep('stone',Math.min(at(a),at(z)),Math.max(at(a),at(z)),points,color,4,step,
      undefined,(s,x)=>1+.19*Math.cos(x*.63+s*.42)+.14*Math.sin(s*.3-x*.4),false,undefined,d,
      (s,x,h)=>{
        const y=height(s,x,h)
        if(y>-.5||Math.abs(x-mid)>rim)plant(s,x,y)
        return y
      })
  }
  surface(.5,reach,profile,slope,0x5e9073,3)
  // Sink the bridge seat into the ground without drawing a face across
  // the track opening. The front of each wing flares away from the rails.
  surface(-.48,.5,[[mid-rim,0],[mid,0],[mid+rim,0]],(s,x)=>
    mix(-.55,Math.min(-1,ground(at(.5),x)-1.5),smoothstep(-.48,.5,(s-d)*into)),0x998877,4)
  for(const side of [-1,1]){
    const x=mid+side*(radius+.39)
    b.box('cement',d,x,cy/2-.32,.79,cy+.78,1.2,0x999587)
    const wing=side<0?profile.slice(0,shoulders.length+1):profile.slice(-shoulders.length-1)
    const toe:ProfilePoint=[mid+side*(rim-.19),-1.5]
    if(side<0)wing.push(toe)
    else wing.unshift(toe)
    surface(-19,.5,wing,(s,q,h)=>{
      const f=ground(s,q)-.75
      if(Math.abs(q-mid)<rim-.1||Math.abs(q-mid)>rim+3&&underRoad(s,q,6))return f
      return mix(f,slope(at(.5),q,h),smoothstep(-19,.5,(s-d)*into))
    },0x70886b,2.8)
    const base=Math.min(-1,ground(d,x)-1.2)
    b.box('cement',d,x,(base-.56)*.5,.87,-.56-base,1.2,0x88857e)
    for(let i=0;i<5;i++)b.box('paint',d-into*.63,x,.58+i*.21,.45,.21,.057,i%2?0xedb638:0x333237)
  }
}
