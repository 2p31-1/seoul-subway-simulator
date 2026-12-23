import {stationSurvey} from '../station-survey.ts'
import {platformAccess} from '../turnout.ts'
import {Batch,tint} from '../geometry.ts'
import type {Course,Platform} from '../../course.ts'

// Suin–Bundang platforms below the station buildings at Cheongnyangni and
// Wangsimni. Sources are in docs/seoul-suin-platforms.md. The slab height,
// girders and bays are estimated from the doors and signs, in metres.
type Apron={left:number,right:number,fence:number}
export const deckHall=(c:Course,st:Platform)=>c.line.code==='Kd'&&(st.stop.code==='K209'||st.stop.code==='K210')
/** Underside of the slab, clear of the overhead line and its hangers. */
export const deckSoffit=7.3
const roof=4.62

export function deckStation(b:Batch,st:Platform,aprons:Apron[],a:number,z:number,lo:number,hi:number){
  // The deck at Wangsimni also covers the island of the Gyeongui-Jungang line.
  const wide=st.stop.code==='K210',near=b.course.dir
  const u=a-5,v=z+5,l=lo-(wide&&near<0?22:6),r=hi+(wide&&near>0?22:6),mid=(l+r)/2,dark=0x57585a
  b.sweep('cement',u,v,[[l,deckSoffit+.9],[l,deckSoffit],[r,deckSoffit],[r,deckSoffit+.9],[l,deckSoffit+.9]],dark,3,8)
  const n=Math.round((v-u)/8.4),pitch=(v-u)/n
  for(let i=0;i<=n;i++){
    const d=u+i*pitch
    b.box('cement',d,mid,deckSoffit-.24,r-l,.48,.7,0x646567)
    // The outer row stands between this platform's roads and the yard.
    for(const x of [lo-.12,hi+.12,...(wide?[near>0?hi+18.2:lo-18.2]:[])])b.box('column',d,x,(deckSoffit-1.4)/2,.5,deckSoffit+1.4,.8,0x7d7c79)
  }
  for(const s of [-1,1]){
    const x=s<0?l:r
    b.sweep('base',u,v,[[x,deckSoffit-.7],[x,deckSoffit+3.4],[x-s*.3,deckSoffit+3.4],[x-s*.3,deckSoffit-.7]],0x9a9c9d,2.2,8)
  }
  for(const d of [u,v])b.box('base',d,mid,deckSoffit+1.35,r-l,4.1,.3,0x9a9c9d)
  b.sweep('base',u,v,[[l,deckSoffit+3.3],[r,deckSoffit+3.3]],0x858789,3,8)
  for(const p of aprons)ceiling(b,st,p,a,z)
  if(wide)neighbour(b,near>0?hi-2.36:lo+2.36,near,a,z)
}

// OSM 848399340/1: the two roads of the Gyeongui-Jungang line lie 5.8 and
// 18.4 m from the nearer Bundang road, with one island between them. Both
// lines have screens and the same ribbed ceiling, photographed in 2026.
function neighbour(b:Batch,x:number,s:number,a:number,z:number){
  const at=(q:number)=>x+s*q,f=b.course.line.train.floor-.026,e=1.65
  const [p,q]=[5.8,18.4],mid=(p+q)/2,w=q-p-2*e
  for(const road of [p,q]){
    b.sweep('stone',a-5,z+5,[[at(road)-1.9,-.62],[at(road)-1.35,-.2],[at(road)+1.35,-.2],[at(road)+1.9,-.62]],0xa39b90,1.7)
    for(let d=a-4.7;d<z+5;d+=.62)b.box('cement',d,at(road),-.21,2.5,.15,.25,0xa9a69f)
    for(const k of [-1,1])b.sweep('steel',a-5,z+5,[[at(road)+k*.7175-.036,-.14],[at(road)+k*.7175-.036,0],[at(road)+k*.7175+.036,0],[at(road)+k*.7175+.036,-.14]],0x8d8580)
  }
  const l=at(mid)-w/2,r=at(mid)+w/2
  b.sweep('cement',a,z,[[l,-.6],[l,f-.02],[r,f-.02],[r,-.6]],0xa3a3a1,2)
  b.sweep('granite',a,z,[[l,f],[r,f]],0xd9d6cf,2.4)
  for(const [edge,k] of [[l,1],[r,-1]]){
    const g=edge+k*.2
    b.sweep('base',a,z,[[g-.12,f+2.3],[g-.12,f+2.92],[g+.12,f+2.92],[g+.12,f+2.3],[g-.12,f+2.3]],0xc9cbcb)
    b.sweep('paint',a,z,[[g-.13,f+2.36],[g-.13,f+2.44]],0x4fa58c)
    b.sweep('paint',a,z,[[g+.13,f+2.44],[g+.13,f+2.36]],0x4fa58c)
    b.sweep('glass',a,z,[[g,f+.1],[g,f+2.3]],0x91a9ac)
    b.sweep('ribs',a,z,[[edge+k*1.5,f+.012],[edge+k*1.8,f+.012]],0xeec546,.29)
    for(let d=a+.2;d<z;d+=2.5)b.box('steel',d,g,f+1.16,.17,2.3,.16,0xc8c9c8)
  }
  b.sweep('base',a,z,[[l,roof],[r,roof]],0x575a5a,1.6)
  for(let i=0;i<=6;i++)b.sweep('base',a,z,[[l+.2+i*(w-.4)/6,roof-.07],[l+.5+i*(w-.4)/6-.3*(i/6),roof-.07]],0xa6aaa8,1)
  for(const o of [-1,1])b.sweep('lamp',a+3,z-3,[[at(mid)+o*2.7-.07,roof-.12],[at(mid)+o*2.7+.07,roof-.12]],0xe5e7df)
  for(let d=a+7;d<z-3;d+=9)b.box('base',d,at(mid),(roof+f)/2,1.06,roof-f,1.26,0xb9c0c1)
}

// Wangsimni has wide pale ribs with grey coffers. The Cheongnyangni panels are
// plain, with narrow joints and square lights.
function ceiling(b:Batch,st:Platform,p:Apron,a:number,z:number){
  const access=platformAccess(b.course,st),lattice=st.stop.code==='K210'
  const tone=stationSurvey(b.course.line.code,st.stop.code),mid=(p.left+p.right)/2
  const n=lattice?Math.round((p.right-p.left)/1.5):Math.round((p.right-p.left)/1.2),w=(p.right-p.left)/n
  const color=lattice?tint(tone.beam??0xcfcabc,1.5):0x8c8a86,width=lattice?.42:.025,drop=lattice?.07:.012
  const free=(x:number)=>Math.abs(x-mid)>1.45
  for(let i=0;i<=n;i++){
    const x=p.left+i*w
    const run=(u:number,v:number)=>b.sweep('base',u,v,[[x-width/2,roof],[x-width/2,roof-drop],[x+width/2,roof-drop],[x+width/2,roof]],color,1.4)
    if(free(x))run(a,z)
    else{run(a,access-6.1);run(access+6.1,z)}
  }
  const step=lattice?1.5:1.2
  for(let d=a+step/2;d<z;d+=step){
    if(Math.abs(d-access)<6.4){
      for(const s of [-1,1])b.box('base',d,mid+s*((p.right-p.left)/4+.72),roof-drop/2,(p.right-p.left)/2-1.44,drop,width,color)
    }else b.box('base',d,mid,roof-drop/2,p.right-p.left,drop,width,color)
  }
}
