import type {Course,Platform} from '../course.ts'
import {HALF,PI,type Batch,type ProfilePoint} from './geometry.ts'
import {support,supports,suspension} from './catenary.ts'
import {gapAt} from './way.ts'
import {platformDetails} from './platform-details.ts'
import {namwiryeHall} from './stations/namwirye-hall.ts'
import {verge} from './verge.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'

type Labels=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
const ivory=0xe4e2dc,aluminium=0xbcc3c4,slate=0x46515a
// t is measured from 821 towards Sanseong. Positive q is on the Wirye
// (Heolleung-ro) side. Dimensions estimated from Esri World Imagery,
// 37.46276 N 127.13923 E, not surveyed. Distances follow the model track.
// Cross-platform access: https://mediahub.seoul.go.kr/archives/2003578
export function namwiryeStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,gap:number,bench:Bench){
  const dir=b.course.dir,at=(t:number)=>st.d+t*dir
  const a=st.d-st.half,z=st.d+st.half,center=gap/2
  const outer=aprons[1].right-center
  // Continuous steel shed, translucent strips along the two door lines
  // and a central bank of dark roof panels. The bridge replaces the roof
  // above the staircase. Leave clearance for the messenger and feeder.
  // Commons: 20211218 남위례역 승강장.jpg, Namwirye station platform.jpg
  const roof=6.96
  const roofSection=(lo:number,hi:number,stairs=false)=>{
    const x=Math.min(at(lo),at(hi)),y=Math.max(at(lo),at(hi))
    const span=(key:string,l:number,r:number,h:number,col:number)=>
      b.sweep(key,x,y,[[center+l,h],[center+r,h]],col)
    span('base',-2.7,2.7,roof,slate)
    for(const s of [-1,1]){
      span('glass',s*2.7,s*4.49,roof,0xcbe9ee)
      const limit=stairs&&s===-dir?outer-3.16:outer+.38
      span('base',s*4.49,s*limit,roof,ivory)
      span('paint',s*4.49,s*limit,roof-.105,0x727c82)
      const beam=platformDetails(b.course.line.code,st.stop.code,-s*dir).beam??aluminium
      for(const q of [2.7,4.48,6.64,outer+.34]){
        if(q>limit)continue
        const u=center+s*q
        b.sweep('steel',x,y,[[u,roof+.06],[u,roof-.22],[u+.095,roof-.22],[u+.095,roof+.06]],beam)
      }
    }
    const count=Math.ceil((hi-lo)/2.48)
    for(let i=0;i<=count;i++){
      const d=at(lo+(hi-lo)*i/count)
      b.box('base',d,center+(stairs?dir*1.77:0),roof-.07,2*outer+.74-(stairs?3.54:0),.19,.075,aluminium)
      b.box('steel',d,center,roof+.055,5.46,.108,.073,aluminium)
    }
  }
  roofSection(-st.half,-8)
  roofSection(-8,1,true)
  roofSection(9,st.half)
  supports(a,z,d=>{
    const shorten=Math.abs(d-at(-2))<6?3.3:0
    b.box('steel',d,center+dir*shorten/2,6.55,2*outer+.2-shorten,.31,.23,aluminium)
    for(const s of [-1,1])suspension(b,d,center+s*gap/2,s,6.4)
  })
  for(const {left,right,fence:s} of aprons){
    const wall=s<0?left:right,edge=s<0?right:left
    const north=s===dir
    const bays=20
    for(const end of [a,z]){
      b.box('cement',end,(left+right)/2,(f-.52)/2,right-left,f+.52,.2,0x838889)
      b.box('glass',end,(left+right)/2,(roof+f)/2,right-left,roof-f,.072,0xa5bcc2)
      for(let i=0;i<=4;i++)b.box('base',end,left+.07+(right-left-.14)*i/4,(roof+f)/2,.14,roof-f,.16,ivory)
      for(const h of [f+.09,f+2.44,roof-.23])b.box('paint',end,(left+right)/2,h,right-left,.31,.17,ivory)
    }
    for(let i=0;i<bays;i++){
      const t=st.half*(2*i/bays-1),d=at(t),next=at(t+2*st.half/bays)
      const start=Math.min(d,next),end=Math.max(d,next)
      const access=north&&t>=-13&&t<13
      const column=wall-s*.15
      b.box('paint',d,column,(roof+f)/2,.29,roof-f,.29,ivory)
      if(north||t< -8||t>4){
        b.box('steel',d,(left+right)/2,roof-.37,right-left,.33,.15,aluminium)
        b.rod('base',b.coord(d,column,roof-1.29),b.coord(d,column-s*1.48,roof-.43),.057,aluminium)
      }
      if(!access){
        b.sweep('glass',start,end,[[wall,f+.53],[wall,roof-.36]],0xd6ecf1)
        // Just outside the platform slab, whose edge shares this plane.
        b.sweep('base',start,end,[[wall+s*.02,-3.6],[wall+s*.02,f+.55]],ivory)
        // Granite ledge with a dark skirting under a deep white window grid,
        // from the station photographs. Sizes are estimates.
        b.sweep('paving',start,end,[[wall+s*.02,f+.55],[wall-s*.4,f+.55],[wall-s*.4,f+.1]],0xb7b3ab,1.6)
        b.sweep('base',start,end,[[wall-s*.385,f+.1],[wall-s*.385,f]],0x33363a)
        for(const h of [f+.55,f+1.62,f+2.28,f+3.5,roof-.47])
          b.sweep('paint',start,end,[[wall-s*.17,h],[wall-s*.17,h+.14],[wall,h+.14]],ivory)
        for(let j=1;j<5;j++)b.box('base',start+(end-start)*j/5,wall-s*.07,(roof+f+.55)/2,.2,roof-f-.55,.13,ivory)
      }
      const m=(start+end)/2
      for(const offset of [1.14,4.73]){
        if(!north&&offset>3&&Math.abs(t)<13)continue
        const q=edge+s*offset
        for(const k of [-1,1])b.box('steel',m+k*2.1,q,roof-1.01,.027,1.58,.027,slate)
        b.box('paint',m,q,roof-1.81,.17,.103,end-start-.12,aluminium)
        b.box('strip',m,q,roof-1.87,.118,.044,end-start-.19,0xf9fffa)
      }
      if(Math.abs(t)<13)continue
      if(i%4===1){
        // The board covers the whole breadth of a flat white pillar.
        const q=wall-s*.25
        b.box('paint',m,q,(roof+f)/2,.096,roof-f,.52,ivory)
        b.face(s===st.side?labels.pole:labels.farPole,m,q-s*.052,f+1.68,.5,.88,-s*HALF)
      }else if(i%4===2)bench(m,wall-s*.73,s)
      else if(i===15)waitingRoom(b,start+.45,end-.45,wall-s*.42,s,f)
      if(s===st.side&&i%3===0){
        const q=edge+s*2.09,screen=i%2===1,w=screen?2.16:2.56,h=screen?.61:.51
        for(const k of [-1,1]){
          b.box('steel',m,q+k*.77,roof-1.49,.043,2.79,.043,slate)
          b.face(screen?labels.led:labels.platform,m+k*.085,q,f+2.75,w,h,k>0?PI:0)
        }
        b.box('rubber',m,q,f+2.75,w+.091,h+.073,.16,0x1f2630)
      }
    }
  }
  concourse(b,st,labels,f,center,outer)
}

/** Glazed waiting room against the windows, with tiled corner posts and a
 * grey fascia. From a station photograph. Position and size are estimates. */
function waitingRoom(b:Batch,a:number,z:number,back:number,s:number,f:number){
  const front=back-s*2.1,mid=(a+z)/2,cross=(back+front)/2,head=f+2.5
  b.box('paint',mid,front,head+.24,.1,.48,z-a,0x6f6b7a)
  for(const d of [a,z])b.box('paint',d,cross,head+.24,2.1,.48,.1,0x6f6b7a)
  b.box('base',mid,cross,head+.46,2.1,.06,z-a,ivory)
  for(const d of [a+.24,z-.24])b.box('base',d,front,f+1.5,.48,3,.48,0xe6ddcd)
  const pane=(d:number,x:number,w:number,l:number)=>{
    b.box('glass',d,x,f+1.72,w,1.56,l,0xd8ecec)
    b.box('paint',d,x,f+.5,w,.88,l,0xbfd6d0)
    b.box('paint',d,x,f+1.18,w+.012,.06,l,0x2c4c9c)
  }
  pane(mid,front,.03,z-a-.96)
  for(const d of [a,z])pane(d,(back+front+s*.24)/2,1.86,.03)
  const n=4
  for(let i=1;i<n;i++)b.box('steel',a+.48+(z-a-.96)*i/n,front,f+1.25,.06,2.5,.05,aluminium)
  for(const d of [a,z])b.box('steel',d,cross,f+1.25,.05,2.5,.06,aluminium)
  b.box('strip',mid,cross,head+.4,.12,.04,z-a-1,0xf8f6e5)
}

function concourse(b:Batch,st:Platform,labels:Labels,f:number,center:number,outer:number){
  const dir=b.course.dir,at=(t:number)=>st.d+dir*t,x=(q:number)=>center+dir*q
  const deck=7.61,top=11.65
  // The Moran-bound platform has its own stairs to the upper gates.
  const stair=x(1.6-outer)
  for(let i=0;i<40;i++){
    const rise=(deck-f)*(i+1)/40,d=at(-7.7+.286*i)
    b.box('granite',d,stair,f+rise/2,2.52,rise,.29,ivory)
    b.box('steel',d-dir*.131,stair,f+rise,2.5,.012,.03,0x5d6264)
  }
  for(const s of [-1,1]){
    const u=stair+s*1.33
    b.box('paint',at(-1.94),u,(deck+f)/2,.13,deck-f,11.9,ivory)
    b.rod('steel',b.coord(at(-7.7),u-s*.1,f+1),b.coord(at(3.52),u-s*.1,deck+.84),.049,slate)
  }
  b.box('base',at(6.3),stair,deck-.35,3.2,.7,5.5,ivory)
  b.box('paint',at(-3.5),stair,top,3.46,.32,9.1,ivory)
  for(const k of [-1,1]){
    const q=stair+k*1.6
    b.box('glass',at(-3.5),q,9.22,.072,4.65,9,0x86bac1)
    for(let t=-8;t<=1;t+=2.25)b.box('paint',at(t),q,9.22,.121,4.65,.105,ivory)
  }
  b.box('glass',at(-8),stair,9.22,3.2,4.65,.072,0x86bac1)
  b.box('strip',at(-3.5),stair,top-.24,.13,.077,8.92,0xf8f6e5)
  b.box('paint',at(-8),stair,f+2.91,2.34,.62,.16,slate)
  b.face(labels.exit,at(-8.09),stair,f+2.91,2.25,.56,dir>0?0:PI)
  // Jamsil-bound platform and ground-level hall on the north side.
  const hall=x(outer+8.5)
  b.box('cement',st.d,hall,f-2.34,17,4.68,26,0x9a9b96)
  for(let i=-4;i<=4;i++){
    b.box('base',at(i*3.25),x(outer+17),(deck+f)/2,.26,deck-f,.27,ivory)
    if(i<4)b.box('glass',at(i*3.25+1.625),x(outer+17),(deck+f)/2,.061,deck-f,3.25,0xb7dbe4)
  }
  for(const side of [-1,1]){
    b.box('glass',at(13*side),hall,(deck+f)/2,17,deck-f,.067,0xbdced5)
    b.box('base',at(13*side),hall,f+.44,17,.88,.12,ivory)
  }
  for(let i=-2;i<=2;i++){
    b.box('steel',at(i*1.1),x(outer+1.5),f+.5,1.7,1,.28,aluminium)
    b.box('light',at(i*1.1),x(outer+.68),f+.9,.08,.056,.22,0x4dfabb)
  }
  b.box('base',st.d,x(outer+.1),f+2.64,.17,.67,2.61,slate)
  b.face(labels.exit,st.d,x(outer),f+2.64,2.5,.63,-dir*HALF)
  // Glazed crossover into the upper floor of the station building.
  const passage=(from:number,to:number,t:number,width:number)=>{
    const u=x((from+to)/2),d=at(t)
    const edge=from<0?from+3.2:from
    b.box('base',d,x((edge+to)/2),deck-.29,to-edge,.58,width,ivory)
    b.box('paint',d,u,top,to-from,.32,width+.49,ivory)
    for(const k of [-1,1]){
      const z=at(t+k*width/2)
      const start=k<0?edge:from,mid=x((start+to)/2)
      b.box('glass',z,mid,(top+deck)/2,to-start,top-deck,.065,0x86bac1)
      b.box('base',z,mid,deck+.42,to-start,.84,.19,0x8f9c9d)
      // Recess the dark fascia under the ivory overhang and cap the sill.
      b.box('paint',at(t+k*(width/2+.13)),mid,top-.3,to-start,.28,.12,slate)
      b.box('steel',z,mid,deck+.88,to-start,.08,.29,aluminium)
      for(let q=start;q<to;q+=2.54)b.box('paint',z,x(q),(top+deck)/2,.095,top-deck,.11,ivory)
      b.box('strip',at(t+k*width*.36),u,top-.24,to-from,.066,.096,0xf8f6e5)
    }
  }
  passage(-outer,outer+3.1,5,8)
  namwiryeHall(b,st,center,labels.exterior)
}

// 2024 trackside photo (Commons 54220767709), EFLHdRhwE2o 00:30–00:53
// and pJ2bq173mHo 01:16–02:07 show lattice portals and open views.
// Short screens on the residential edges are illustrative. Their limits
// are estimated from the neighbouring blocks, not a wall survey.
const screens=[
  {start:-372,end:-237,side:1},
  {start:132,end:339,side:-1},
  {start:264,end:432,side:1}
]
// The Sanseong hillside climbs more steeply in the final cutting.
const wallHeight=(t:number)=>t>0?Math.max(0,(t-423)*.038):Math.max(0,(-t-426)*.043)
/** Height over the rails of the walls that `namwiryeApproach` draws, 3.72 m from the outer tracks. */
export function namwiryeWall(c:Course,d:number){
  const st=c.nearest(d)
  return c.line.code==='K8'&&st.stop.code==='821'?wallHeight((d-st.d)*c.dir):undefined
}
function boundary(b:Batch,a:number,z:number,st:Platform,side:number,edge:number){
  const dir=b.course.dir
  const at=(t:number)=>st.d+dir*t
  const lo=Math.min((a-st.d)*dir,(z-st.d)*dir),hi=lo+z-a
  for(const run of screens){
    if(run.side!==side*dir||lo>=run.end||hi<=run.start)continue
    const start=Math.min(at(run.start),at(run.end)),end=Math.max(at(run.start),at(run.end))
    const u=Math.max(start,a),v=Math.min(end,z),x=edge+side*.19
    b.sweep('glass',u,v,[[x,1.49],[x,3.29]],0x94c4c8)
    for(const y of [.29,.69,1.09]){
      b.sweep('paint',u,v,[[x,y],[x-side*.03,y+.036],[x-side*.03,y+.396]],0x9aafb1)
    }
    for(const h of [1.49,2.39,3.29])b.sweep('base',u,v,[[x-.044,h-.033],[x-.044,h+.035],[x+.044,h+.035],[x+.044,h-.033]],slate)
  }
  for(let i=Math.ceil(lo/3);i*3<=hi;i++){
    const t=i*3,d=at(t)
    if(d<a||d>=z)continue
    if(screens.some(r=>side*dir===r.side&&t>=r.start&&t<=r.end)){
      b.box('base',d,edge+side*.19,1.82,.15,3.02,.121,slate)
      b.box('steel',d,edge+side*.11,1.82,.035,3.02,.144,aluminium)
    }
    const height=wallHeight(t)
    if(height<.1)continue
    const x=edge+side*.59
    b.box('cement',d,x,(height-1.25)/2,.44,height+1.25,3.031,0x96948a)
    b.box('base',d,x,height,.57,.172,3.032,0xbdbdb4)
    b.box('base',d-1.47,x-side*.219,(height-.55)/2,.021,height+.55,.053,slate)
    if(i%8===0){
      b.box('paint',d,x-side*.26,height-.27,.11,.22,.91,slate)
      b.box('strip',d,x-side*.326,height-.28,.052,.1,.83,0xf9e8ce)
    }
  }
}

// Dedicated at-grade section. Do not extrapolate Sanseong's deep
// station elevation into an artificial 27 m high wall at this portal.
export function namwiryeApproach(b:Batch,a:number,z:number,st:Platform){
  const c=b.course
  const gap=gapAt(c,(a+z)/2)
  b.sweep('stone',a,z,[[-3,-.48],[gap+3,-.48]],0x817968,2)
  for(const side of [-1,1]){
    const axis=()=>side>0?gap:0
    const bank:ProfilePoint[]=[[1.72,-.31],[2.53,-.44],[3.06,-.48],[4.8,-1.64],[9.1,-8.2],[13,-17]]
    b.sweep('stone',a,z,bank.map(([x,y])=>[side*x,y]),0x8e8571,2,2,axis)
    verge(b,a,z,side,axis)
    const u=axis()+side*2.18
    b.sweep('cement',a,z,[[u-.18,-.43],[u-.18,-.23],[u+.18,-.23],[u+.18,-.43]],0xbcb7aa)
    const edge=axis()+side*3.13
    b.sweep('base',a,z,[[edge,-.7],[edge,.29],[edge+side*.17,.29],[edge+side*.17,-.7]],0x97958d)
    boundary(b,a,z,st,side,edge)
    const first=Math.ceil((a-st.d)/3)
    for(let j=first;st.d+3*j<z;j++)b.box('steel',st.d+3*j,edge,.76,.067,1.24,.071,aluminium)
    for(const h of [.64,1.09,1.37])b.sweep('steel',a,z,[[edge,h],[edge,h+.042]],aluminium)
  }
  supports(a,z,d=>support(b,d,[0,gap],-2.72,gap+2.72))
}
