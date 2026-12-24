import type {Hall} from '../concourse.ts'
import {HALF,random,tint,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {potted} from '../seoul-facades.ts'
import {stone} from './incheon2.ts'

/** Shrubs and flowers of an indoor bed. `spot` gives the ground at a share of
 * its length and depth. Every third plant stands tall at the back, but only
 * beyond `clear` of the length, where nothing on the wall is covered. */
export function planting(b:Batch,seed:number,count:number,tall:number,
  spot:(along:number,deep:number)=>{x:number,y:number,z:number},clear=0){
  const rng=random(seed)
  for(let i=0;i<count;i++){
    const low=i%3>0||(i+.5)/count<clear,deep=low?rng()*.7:.55+rng()*.3,p=spot((i+.5)/count,deep)
    const h=low?.35+rng()*.35:tall*(.75+rng()*.25)
    potted(b,p.x,p.y,p.z,h,rng,h*(low?1.5:.7))
  }
}

/** Grey stone behind falling water, washed by pink lamps in soft streaks (#40666). */
function waterWall(b:Batch){
  const key='water-wall'
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(512,336,(ctx,w,h)=>{
    ctx.fillStyle='#a8a1a8';ctx.fillRect(0,0,w,h)
    for(const [at,wide,strength] of [[.06,.1,.55],[.25,.08,.45],[.43,.1,.7],[.57,.07,.6],[.75,.07,.3],[.93,.08,.7]]){
      const wash=ctx.createLinearGradient((at-wide)*w,0,(at+wide)*w,0)
      wash.addColorStop(0,'rgba(214,132,204,0)');wash.addColorStop(.5,`rgba(214,132,204,${strength})`);wash.addColorStop(1,'rgba(214,132,204,0)')
      ctx.fillStyle=wash;ctx.fillRect(0,0,w,h)
    }
    const fade=ctx.createLinearGradient(0,0,0,h)
    fade.addColorStop(0,'rgba(150,146,150,.5)');fade.addColorStop(.35,'rgba(150,146,150,0)');fade.addColorStop(1,'rgba(150,146,150,.65)')
    ctx.fillStyle=fade;ctx.fillRect(0,0,w,h)
    ctx.fillStyle='rgba(90,84,92,.35)'
    for(let i=1;i<6;i++)ctx.fillRect(i*w/6,0,1.5,h)
    ctx.fillRect(0,h/2,w,1.5)
  }),.8)
  return key
}

export type Garden='curb'|'basin'
/** A bed along the wall outside the gates of a ticket hall. `curb` is a winding
 * granite edge below the map (#40626 at I219, #40641 at I216), `basin` a black
 * stone one with a lit wall of water between two pillars (#40666 at I212). The
 * photographs do not show where the beds lie; place and sizes are estimates. */
export function hallGarden(b:Batch,{y,gate,z,left}:Hall,kind:Garden,seed:number){
  const from=gate+7.2,to=Math.min(gate+14.4,z-2.6),len=to-from,basin=kind==='basin'
  const n=basin?1:16,high=basin?.5:.46,edge=basin?tint(0x35373b,3):stone(0xb9b7b1,5),key=basin?'paving-gloss':'granite'
  // Depth of the bed. Both ends of the winding edge run back to the wall.
  const deep=(t:number)=>basin?1.25:(.86+.2*Math.sin(t*9.4))*Math.min(1,Math.sqrt(Math.min(t,1-t)*9)+.02)
  const p=(t:number,u:number,h:number)=>b.coord(from+len*t,left+u,y+h)
  for(let i=0;i<n;i++){
    const t=i/n,v=(i+1)/n,q=deep(t),r=deep(v),k=.2,inner=(u:number)=>Math.max(.01,u-k)
    b.quad(key,p(t,q,0),p(v,r,0),p(v,r,high),p(t,q,high),edge)
    b.quad(key,p(t,q,high),p(v,r,high),p(v,inner(r),high),p(t,inner(q),high),edge)
    b.quad('base',p(t,inner(q),high-.04),p(v,inner(r),high-.04),p(v,.005,high-.04),p(t,.005,high-.04),basin?0xa7ab98:0x4b6136)
  }
  if(basin)for(const t of [0,1])b.quad(key,p(t,0,0),p(t,1.25,0),p(t,1.25,high),p(t,0,high),edge)
  const mid=(from+to)/2
  if(basin){
    for(const o of [-1.75,1.75])b.box('paving-gloss',mid+o,left+.36,y+1.3,.7,2.6,.62,edge)
    b.box('granite',mid,left+.2,y+1.45,.3,1.9,2.9,stone(0xc9b3bf,9))
    b.box('paving-gloss',mid,left+.34,y+.6,.62,.24,2.9,edge)
    b.face(waterWall(b),mid,left+.356,y+1.45,2.88,1.88,HALF)
  }
  planting(b,seed,basin?16:22,1.5,(t,u)=>{
    // Nothing grows before the wall of water.
    const s=basin?(t<.5?t*.5:1-(1-t)*.5):t*.94+.03
    return p(s,.12+(deep(s)-.36)*(1-u),high-.04)
  },basin?0:.66)
}
