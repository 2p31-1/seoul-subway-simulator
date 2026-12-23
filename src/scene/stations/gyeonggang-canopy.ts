import {Batch} from '../geometry.ts'
import type {ProfilePoint} from '../geometry.ts'
import {strip,stripWraps} from './express-plaques.ts'
import {crossBeam} from './cross-beam.ts'
import {stationSurvey} from '../station-survey.ts'
import {platformAccess} from '../turnout.ts'
import type {Course,Platform} from '../../course.ts'

// Gonjiam to Yeoju, and four ground-level Suin stops. Every platform has its own roof with a box girder along
// the middle and arched ribs that rise from it to both edges. Photographs
// are listed in docs/seoul-gyeonggang-platforms.md and in
// docs/seoul-suin-platforms.md. Heights and bays are
// estimated from the screen doors, signs and people, in metres.
type Plan={ceiling:number,beam:number,post:number,floor?:'band'|'patch',room?:number,
  /** Square paving patch round the post instead of a dark disc. */
  square?:boolean,
  /** Flared steel shoe under each post. */
  shoe?:boolean,
  /** Black and yellow tape: from and to above the floor, and whether it goes round the post too. */
  tape?:[number,number,boolean]}
const suin:Record<string,Plan>={
  K249:{ceiling:0x8d8683,beam:0x2f8f78,post:0x3d9585,tape:[1.35,1.55,true]},
  K250:{ceiling:0x7d7672,beam:0x2f8a74,post:0x35877a,shoe:true,tape:[.42,1.42,false]},
  K266:{ceiling:0x857b72,beam:0xcfc6ba,post:0xd9d1c8},
  K267:{ceiling:0x75695f,beam:0xb99f82,post:0xc9b79c}
}
const plans:Record<string,Plan>={
  K415:{ceiling:0x6f655c,beam:0xe0dacd,post:0xe4dfd8,floor:'patch'},
  K416:{ceiling:0x6d645c,beam:0xdcdad3,post:0xe3e6e7,floor:'band',room:0xeceae4},
  K417:{ceiling:0x716a68,beam:0xe2dfd6,post:0xe1e2df,floor:'band',room:0xe6e4de},
  K418:{ceiling:0x69635c,beam:0xbdb5a8,post:0xd8d8d3,room:0xd58e7a,square:true},
  K419:{ceiling:0x6b6a6b,beam:0xd6d2ca,post:0xd9dad8,room:0xc05a56},
  K420:{ceiling:0x757475,beam:0xcfcdc7,post:0xd4d6dd,room:0xb75648,square:true}
}

export type GullRoof={plan:Plan,valley:number,rise:number,at:(x:number,center:number,half:number)=>number}
export function gullRoof(c:Course,st:Platform):GullRoof|undefined{
  const plan=c.line.code==='Kh'?plans[st.stop.code]:c.line.code==='Kd'?suin[st.stop.code]:undefined
  if(!plan)return
  const valley=4.98,rise=1.02
  // The underside is highest a little inside the outer edge.
  const at=(x:number,center:number,half:number)=>{
    const t=Math.min(1,Math.abs(x-center)/half)/.82
    return valley+rise*(1-(1-t)**2)
  }
  return {plan,valley,rise,at}
}

// Yeoju has its room in the middle of the island, beyond the steps.
export const gullRoomAt=(c:Course,st:Platform)=>st.side>0?platformAccess(c,st)-27*c.dir:st.d-20*c.dir
export const gullRoom=(c:Course,st:Platform)=>gullRoof(c,st)?.plan.room

const steps=[.06,.24,.44,.66,.85,1]
export function gullCanopy(b:Batch,st:Platform,roof:GullRoof,a:number,z:number,left:number,right:number,f:number,access:number,plinth:number,
  open?:{a:number,z:number,side:number},well?:[number,number],plate?:string){
  const {plan,valley}=roof,center=(left+right)/2,half=(right-left)/2+.12
  const at=(x:number)=>roof.at(x,center,half)
  const tone=stationSurvey(b.course.line.code,st.stop.code)
  const beam=plan.beam,wide=right-left>7
  const clear=1.24/half,runs=well?[[a-.35,well[0]],[well[1],z+.35],[...well]]:[[a-.35,z+.35]]
  for(const s of [-1,1])for(const [u,v] of open?.side===s?[[a-.35,Math.min(open.a,z+.35)],[Math.max(open.z,a-.35),z+.35]].filter(([p,q])=>q>p+.4):runs){
    // The roof parts in the middle where steps climb through it.
    const cut=well&&u===well[0]
    const row=(cut?[clear,...steps.filter(t=>t>clear+.04)]:[0,...steps]).map(t=>center+s*half*t)
    b.sweep('base',u,v,row.map((x):ProfilePoint=>[x,at(x)+.27]),0x9a9c9b,1.6)
    b.sweep('base',u,v,row.map((x):ProfilePoint=>[x,at(x)+.13]),plan.ceiling,1.6)
    // Folded gutter along the outer edge.
    const x=center+s*half,y=at(x)
    b.sweep('paint',u,v,[[x-s*.2,y+.02],[x+s*.05,y-.04],[x+s*.07,y+.33],[x-s*.02,y+.33]],beam)
    for(const t of cut?[.6,.8]:[.3,.55,.8]){
      const q=center+s*half*t,h=at(q)
      b.sweep('paint',u,v,[[q-.045,h+.12],[q-.045,h],[q+.045,h],[q+.045,h+.12]],beam)
    }
  }
  // The girder and the cable tray beside it.
  for(const [u,v] of well?[[a-.2,well[0]],[well[1],z+.2]]:[[a-.2,z+.2]]){
    b.sweep('paint',u,v,[[center-.19,valley+.12],[center-.19,valley-.3],[center+.19,valley-.3],[center+.19,valley+.12]],beam)
    for(const s of [-1,1])b.sweep('steel',u,v,[[center+s*.38,valley+.1],[center+s*.38,valley-.02],[center+s*.62,valley-.02],[center+s*.62,valley+.16]],0x7e8283)
  }
  const bays=Math.ceil((z-a)/7.3),pitch=(z-a)/bays
  for(let i=0;i<bays;i++){
    const d=a+(i+.5)*pitch
    for(const off of [-pitch/3,0,pitch/3]){
      const gone=open&&d+off>open.a-.1&&d+off<open.z+.1?open.side:0
      rib(b,d+off,center,half,at,off===0,beam,gone,well&&d+off>well[0]-.1&&d+off<well[1]+.1?clear:0)
    }
    // Pairs stand clear of the steps. Yeoju has two rows all along.
    const stairs=Math.abs(d-access)<11&&!open,pair=wide||stairs,lone=open?center-open.side*.75:center
    for(const x of pair?[center-(wide?1.95:1.41),center+(wide?1.95:1.41)]:[lone]){
      const top=pair||open?at(x)-.16:valley-.28
      if(tone.round===false){
        b.box('paint',d,x,(f+top)/2,.44,top-f,.44,tone.postColor??plan.post)
        b.box('steel',d,x,f+plinth/2,.48,plinth,.48,0x8f8d8a)
      }else{
        b.pole('paint',d,x,(f+top)/2,.165,top-f,tone.postColor??plan.post)
        b.pole('steel',d,x,f+plinth/2,.2,plinth,0x9a9d9e)
      }
      if(plan.shoe){
        b.box('granite',d,x,f+.006,1.3,.014,1.3,0x74736f)
        shoe(b,d,x,f)
      }else if(plan.square)b.box('granite',d,x,f+.004,.98,.01,.98,0x7f7e7c)
      else b.pole('granite',d,x,f+.006,.52,.014,0x565759)
      if(plan.tape?.[2])tape(b,d,x,f,.17,plan.tape)
      if(plate&&stripWraps(st.stop.code))for(const o of [-1,1])b.wrap(plate,d,x,f+1.95,strip.r,strip.height,o*Math.PI/2)
      b.face('shadow',d,x,f+.036,2.16,2.8,0,0xffffff,-Math.PI/2)
      if(i%2===0){
        // Bright rainwater pipe with an elbow under the girder.
        const q=d+.24
        b.pole('chrome',q,x,(f+top-.55)/2,.055,top-.55-f,0xc9cccd)
        if(plan.tape)tape(b,q,x,f,.06,plan.tape)
        b.rod('chrome',b.coord(q,x,top-.56),b.coord(q-.16,pair?x-Math.sign(x-center)*.7:x+.24,top-.12),.055,0xc9cccd)
      }
    }
  }
  if(plan.floor){
    // Dark granite stops short of the tactile paving at the doors.
    const step=plan.floor==='band'?2.95:1.8,n=Math.floor((z-a-3)/step)
    for(let i=0;i<=n;i++){
      const d=a+1.5+i*step
      if(!open&&Math.abs(d-access)<8.3)continue
      // Beside the steps only the strip next to the doors is left.
      const tight=open&&d>open.a-4&&d<open.z+3?1:0
      const w=right-left-(tight?4.9:2.7)
      if(plan.floor==='band')b.box('granite',d,tight?center-open!.side*1.05:center,f+.004,w,.016,.6,0x626365)
      else b.box('granite',d,center+(i%2?-1:1)*w*.27,f+.004,w*.44,.016,.88,0x707070)
    }
  }
}

/** Bright steel skirt that spreads from the post to the floor. */
function shoe(b:Batch,d:number,x:number,f:number){
  const n=10,p=(i:number,r:number,y:number)=>b.coord(d+Math.cos(i/n*Math.PI*2)*r,x+Math.sin(i/n*Math.PI*2)*r,f+y)
  for(let i=0;i<n;i++)b.quad('chrome',p(i,.36,.014),p(i+1,.36,.014),p(i+1,.19,.3),p(i,.19,.3),0xc9cccd)
}

/** Black tape with slanting yellow stripes round a post or a pipe. */
function tape(b:Batch,d:number,x:number,f:number,r:number,[from,to]:[number,number,boolean]){
  // The flat faces have to clear the round shaft, and one stripe climbs one step per turn.
  const n=r>.1?10:6,out=(r+.008)/Math.cos(Math.PI/n),count=Math.max(1,Math.round((to-from)/.2)),step=(to-from)/count
  b.pole('paint',d,x,f+(from+to)/2,r+.004,to-from,0x1d1d1c)
  const p=(i:number,y:number)=>b.coord(d+Math.cos(i/n*Math.PI*2)*out,x+Math.sin(i/n*Math.PI*2)*out,f+Math.max(from,Math.min(to,y)))
  for(let k=-1;k<count;k++)for(let i=0;i<n;i++){
    const y=from+(k+i/n)*step,next=y+step/n
    if(next+step/2>from&&y<to)b.quad('paint',p(i,y),p(i+1,next),p(i+1,next+step/2),p(i,y+step/2),0xe8c22c)
  }
}

function rib(b:Batch,d:number,center:number,half:number,at:(x:number)=>number,main:boolean,color:number,gone:number,from=0){
  const cuts=(main?[0,.24,.5,.76,1]:[.06,.36,.68,1]).filter(t=>t>from)
  if(from)cuts.unshift(from)
  const deep=main?.26:.13,wide=main?.15:.1
  for(const s of [-1,1])if(s!==gone)for(let i=1;i<cuts.length;i++){
    const u=center+s*half*cuts[i-1],v=center+s*half*cuts[i]
    crossBeam(b,'paint',d,u,at(u)-deep/2,v,at(v)-deep/2,wide,deep,color)
  }
}

// Heated waiting room with large panels, a window band and a glazed door
// towards the trains. It has panels on every side at Sejong and Yeoju.
export function gullWaiting(b:Batch,d:number,x:number,f:number,inner:number,color:number,width:number,length:number){
  const h=2.95,sill=.92,head=2.12,frame=0xbfc3c2,joint=0xd9cfc6
  const s=inner||1
  b.box('base',d,x,f+h+.05,width+.16,.12,length+.16,0x8d8f8e)
  for(const k of [-1,1]){
    const face=x+k*width/2,door=k===s
    // The door leaves an opening in the middle of the long side.
    const parts=door?[[-length/2,-.95],[.95,length/2]]:[[-length/2,length/2]]
    for(const [u,v] of parts){
      const m=d+(u+v)/2,l=v-u
      b.box('base',m,face,f+sill/2,.1,sill,l,color)
      b.box('rubber',m,face+k*.004,f+.06,.102,.12,l,0x3f4142)
      b.box('glass',m,face,f+(sill+head)/2,.03,head-sill,l-.12,0x86aaa3)
      for(const y of [sill,head])b.box('steel',m,face,f+y,.13,.06,l,frame)
      const n=Math.max(1,Math.round(l/1.25))
      for(let i=0;i<=n;i++){
        const q=d+u+l*i/n
        b.box('steel',q,face,f+(sill+head)/2,.12,head-sill,.05,frame)
        b.box('steel',q,face+k*.051,f+sill/2+.06,.006,sill-.12,.02,joint)
        b.box('steel',q,face+k*.051,f+(head+h)/2,.006,h-head,.02,joint)
      }
    }
    b.box('base',d,face,f+(head+h)/2,.1,h-head,length,color)
    if(door){
      for(const q of [-.95,0,.95])b.box('steel',d+q,face+k*.03,f+head/2,.07,head,.06,frame)
      b.box('glass',d,face+k*.02,f+head/2,.03,head,1.84,0x9dbcb5)
    }
  }
  for(const k of [-1,1]){
    const q=d+k*length/2
    b.box('base',q,x,f+sill/2,width,sill,.1,color)
    b.box('base',q,x,f+(head+h)/2,width,h-head,.1,color)
    b.box('glass',q,x,f+(sill+head)/2,width-.12,head-sill,.03,0x86aaa3)
    for(const y of [sill,head])b.box('steel',q,x,f+y,width,.06,.13,frame)
    for(const o of [-1,0,1])b.box('steel',q,x+o*(width/2-.05),f+(sill+head)/2,.07,head-sill,.12,frame)
  }
  // Seats along the back wall are visible through the windows.
  b.box('paint',d,x-s*(width/2-.4),f+.43,.42,.07,length-1,0x9a6a3e)
  for(const k of [-1,0,1])b.box('steel',d+k*(length/2-1),x-s*(width/2-.4),f+.2,.34,.4,.08,frame)
}
