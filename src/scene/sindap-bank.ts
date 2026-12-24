import type {Course} from '../course.ts'
import {smoothstep} from '../lines.ts'
import {random,type Batch} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {grassClump,vergeLand} from './verge.ts'
import {outerAxis} from './way.ts'

// On the right of trains from Sindap to Yongdu the cutting has no wall. Weeds
// climb from a low curb to the street, with a white rail and a green mesh
// fence along the top and tall trees behind. Window view 0bzcHL, 556 to 648 m
// from Yongdu. Distances come from the time in the footage and may be off by
// 100 m, so the bank fills the whole stretch before the tunnel wall.
const start=130,end=390,curb=.5
/** Foot of the retaining walls beside the outer track, see way.ts. */
const foot=2.83
type Bank={a:number,z:number,side:number}
const known=new WeakMap<Course,Bank|null>()
export function sindapBank(c:Course):Bank|undefined{
  let bank=known.get(c)
  if(bank===undefined){
    const from=c.line.code==='K2S'?c.stations.find(s=>s.stop.name==='신답'):undefined
    const next=from&&c.stations.some(s=>s.stop.name==='용두')
    const u=from?from.d+c.dir*start:0,v=from?from.d+c.dir*end:0
    known.set(c,bank=next?{a:Math.min(u,v),z:Math.max(u,v),side:c.dir*c.layoutSign((u+v)/2)}:null)
  }
  return bank??undefined
}
const rise=(c:Course,d:number)=>Math.max(curb,c.surfaceLevel(d)-c.frame(d).y)
/** Width of the bank beside the line of the walls. */
const width=(c:Course,d:number)=>Math.min(6,(rise(c,d)-curb)*1.5)
/** True where the wall gives way to the bank. */
export function banked(c:Course,d:number,side:number){
  const bank=sindapBank(c)
  return !!bank&&side===bank.side&&d>=bank.a&&d<=bank.z
}
/** How much farther than the walls the ground is left out on one side. It
 * runs on past both ends, because the terrain only knows every 32 m. */
export function bankReach(c:Course,d:number,side:number){
  const bank=sindapBank(c)
  if(!bank||side!==bank.side)return 0
  const away=Math.max(bank.a-d,d-bank.z,0)
  return width(c,d)*(1-smoothstep(32,64,away))
}

/** Neighbouring seeds would otherwise draw the clumps in slanting rows. */
const scatter=(i:number)=>{
  let h=Math.imul(i^i>>>15,0x2c1b3c6d)
  h=Math.imul(h^h>>>12,0x297a2d39)
  return h^h>>>15
}
const weeds=0x4c6a2c
export function drawSindapBank(b:Batch,a:number,z:number){
  const c=b.course,bank=sindapBank(c)
  if(!bank||z<=bank.a-68||a>=bank.z+68)return
  const s=bank.side,edge=(d:number)=>outerAxis(c,d,s)+s*foot,level=(d:number)=>rise(c,d)
  // Level ground closes the wider gap in the terrain behind the crest.
  const apron=(from:number,to:number,inner:(d:number)=>number)=>{
    if(to>from)b.sweep('stone',from,to,[[0,-.06],[s*1,-.06]],weeds,4,4,d=>edge(d)+s*inner(d),undefined,false,d=>width(c,d)+4-inner(d),0,(d,_x,y)=>y+level(d))
  }
  apron(Math.max(a,bank.a-68),Math.min(z,bank.a),()=>.19)
  apron(Math.max(a,bank.z),Math.min(z,bank.z+68),()=>.19)
  const from=Math.max(a,bank.a),to=Math.min(z,bank.z)
  if(to<=from)return
  apron(from,to,d=>width(c,d))
  b.sweep('cement',from,to,[[-.15,-.9,.4],[-.15,curb,.8],[.15,curb],[.15,-.9]],0xb0a69a,2,3,edge)
  // The bank swells a little below the crest.
  b.sweep('stone',from,to,[[0,0,.7],[s*.45,.56,.9],[s*.8,.88],[s*1,1]],weeds,4,4,edge,undefined,false,d=>width(c,d),0,(d,_x,y)=>curb-.05+y*(level(d)-curb))
  const crest=(d:number)=>edge(d)+s*(width(c,d)+.3)
  const on=(_d:number,_x:number,y:number)=>y+level(_d)
  b.sweep('steel',from,to,[[-.03,.86],[-.03,.93],[.03,.93],[.03,.86]],0xe4e4de,2,3,crest,undefined,false,undefined,0,on)
  for(let y=.3;y<1.7;y+=.2)b.sweep('steel',from,to,[[s*.9,y],[s*.9,y+.03]],0x4f8267,2,3,crest,undefined,false,undefined,0,on)
  for(let i=Math.ceil((from-bank.a)/2.5);bank.a+i*2.5<to;i++){
    const d=bank.a+i*2.5,x=crest(d),h=level(d)
    b.box('steel',d,x,h+.42,.05,.9,.05,0xe4e4de)
    b.box('steel',d,x+s*.9,h+.85,.06,1.8,.06,0x466750)
  }
  for(const d of [bank.a,bank.z])if(d>=a&&d<=z){
    // Wing wall across each end of the bank.
    const w=width(c,d),h=level(d)
    b.box('cement',d,edge(d)+s*w/2,h/2-.3,w+.38,h+.6,.3,0x958d82)
  }
  const land=vergeLand.get(c)
  for(let i=Math.ceil((from-bank.a)/.4);bank.a+i*.4<to;i++){
    const d=bank.a+i*.4,rng=random(scatter(i))
    const t=.06+rng()*.9,w=width(c,d)
    if(b.kit.has('Seoul foliage')&&i%19===8){
      const p=b.coord(d,crest(d)+s*(1.9+rng()*1.3),level(d)),high=6+rng()*4,wide=4+rng()*2.5
      if(!land||land.plantingClear(p.x,p.z,wide))tree(b,p.x,p.y,p.z,high,rng,wide)
    }
    // The clumps stand on the swelling profile above.
    const y=t<.45?t*.56/.45:t<.8?.56+(t-.45)*.32/.35:.88+(t-.8)*.6
    grassClump(b,d,edge(d)+s*t*w,curb-.05+y*(level(d)-curb),.4+rng()*.6,rng)
  }
}
