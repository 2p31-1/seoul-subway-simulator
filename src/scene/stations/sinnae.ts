import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {supports} from '../catenary.ts'
import {finishPitch} from '../platform-finish.ts'

type Labels=ReturnType<typeof signs>
const panel=0xa9aaab,joint=0x8f9193,skirting=0x7d7a75,dark=0x2d2f31,duct=0x8b8e8f,tray=0x6d6f70
const HALF=Math.PI/2

/** Sinnae on Line 6 is one road and one platform inside a hall at ground
 * level beside the depot. Seen in the photographs of the platform: the panel
 * wall with its high strip window, square piers, bare dark ceiling with ducts
 * and trays, light strip over the doors, benches, boards and the end door.
 * The wall behind the train and the outside of the hall were not in any
 * photograph. They are plain estimates. Sources are listed in
 * docs/seoul-underground-platforms.md. */
export function sinnaeStation(b:Batch,st:Platform,apron:Apron,labels:Labels,f:number,ground:number){
  const s=st.side,a=st.d-st.half,z=st.d+st.half,e=st.edge
  const back=s>0?apron.right:-apron.left,far=-2.86,roof=f+5.72
  // Everything below is laid out across the track, positive to the platform.
  const across=(points:number[][])=>points.map(([x,y])=>[s*x,y] as [number,number])
  const run=(key:string,lo:number,hi:number,points:number[][],color:number)=>b.sweep(key,lo,hi,across(points),color,2)
  // The wide end without a wall lies at the terminal end of the train.
  const lobby=st.d+b.course.dir*(st.half-23)
  const lo=b.course.dir>0?a:lobby,hi=b.course.dir>0?lobby:z
  const u=b.course.dir>0?lobby:a,v=b.course.dir>0?z:lobby,deep=back+5.4

  // Platform wall: flush panels, a stone skirting and the strip window.
  const sill=f+3.36,head=f+4.18
  run('base',lo,hi,[[back,f],[back,sill]],panel)
  run('base',lo,hi,[[back-.02,f],[back-.02,f+.17]],skirting)
  for(const y of [1.02,2.34])run('base',lo,hi,[[back-.004,f+y],[back-.004,f+y+.016]],joint)
  for(let d=lo+1.2;d<hi;d+=2.4)b.box('base',d,s*(back-.002),(f+sill)/2+.09,.008,sill-f-.18,.016,joint)
  run('light',lo,hi,[[back+.09,sill],[back+.09,head]],0xc3cbd0)
  run('base',lo,hi,[[back,sill],[back+.14,sill]],panel)
  run('base',lo,hi,[[back,head],[back,roof]],dark)
  for(let d=lo;d<=hi;d+=1.2)b.box('steel',d,s*(back+.06),(sill+head)/2,.06,head-sill,.055,0x57595a)
  // Square piers carry the roof, one to every third panel joint.
  const piers:number[]=[]
  for(let d=lo+4.6;d<hi-1;d+=9.6)piers.push(d)
  for(const d of piers){
    b.box('base',d,s*(back-.44),(f+roof)/2,.92,roof-f,1.3,panel)
    b.box('base',d,s*(back-.44),f+.085,.95,.17,1.33,skirting)
  }
  // The lobby is deeper. Two free piers and dark walls frame it.
  b.sweep('paving-open',u,v,across([[back,f],[deep,f]]),0xa7a198,finishPitch.paving)
  run('base',u,v,[[deep,f],[deep,f+3]],dark)
  run('glass',u,v,[[deep,f+3],[deep,roof]],0x9fb0b4)
  for(const t of [.3,.76])b.box('base',u+(v-u)*t,s*(back+.1),(f+roof)/2,1.1,roof-f,1.1,panel)
  b.box('base',lobby,s*(back+deep)/2,(f+roof)/2,deep-back,roof-f,.2,panel)

  // Dark slab and joists above the services.
  run('base',a,z,[[far,roof],[back+.1,roof]],dark)
  run('base',u,v,[[back,roof],[deep,roof]],dark)
  for(let d=a+2.4;d<z;d+=4.8)b.box('base',d,s*(far+back)/2,roof-.17,back-far,.34,.24,0x242628)
  // Sheet-metal duct over the middle, trays and pipes either side.
  const middle=(e+back)/2
  run('steel',a+1,z-1,[[middle-.36,roof-.62],[middle-.36,roof-1.02],[middle+.36,roof-1.02],[middle+.36,roof-.62],[middle-.36,roof-.62]],duct)
  for(let d=a+2.6;d<z-1;d+=2.4)b.box('steel',d,s*middle,roof-.82,.79,.45,.045,0x9b9e9f)
  for(const [x,w] of [[middle+.86,.36],[middle+1.36,.3]])
    run('steel',a+1,z-1,[[x-w/2,roof-.78],[x-w/2,roof-.88],[x+w/2,roof-.88],[x+w/2,roof-.78]],tray)
  for(const [x,y,r] of [[middle-.66,.74,.055],[middle-.86,.94,.04],[back-.2,1.12,.05]])
    for(let d=a+1;d<z-1;d+=12)b.pipe('paint',d,Math.min(d+12,z-1),s*x,roof-y,r,0xa6a8a7)
  for(let d=a+2.4;d<z-1;d+=4.8)for(const x of [middle-.5,middle+.5,middle+1.6])
    b.box('steel',d,s*x,roof-.5,.022,.76,.022,0x77797a)

  // A continuous bright strip hangs over the screen doors.
  const lamp=e+.62,low=f+3.52
  run('lamp',a+.5,z-.5,[[lamp-.31,low],[lamp+.31,low]],0xf4f8ff)
  run('steel',a+.5,z-.5,[[lamp-.33,low+.01],[lamp-.33,low+.1],[lamp+.33,low+.1],[lamp+.33,low+.01]],0xb9bcbd)
  for(let d=a+2;d<z;d+=4.8)for(const x of [-.25,.25])
    b.box('steel',d,s*(lamp+x),(low+.1+roof)/2,.02,roof-low-.1,.02,0x77797a)

  // Benches of reddish brown slats on grey frames, and framed name boards.
  for(const [i,d0] of piers.entries()){
    const d=d0+4.8
    if(d>hi-2)continue
    if(i%2===0){
      const p=labels.plaque!
      b.box('base',d,s*(back-.02),f+1.83,.04,p.height,p.width,p.edge??0xa8522b)
      b.face(labels.nameFor(false),d,s*(back-.045),f+1.83,p.width-.09,p.height-.09,-s*HALF)
    }
    if(i%4!==3)for(const o of i%2?[0]:[-1.02,1.02])seat(b,d+o,s*(back-.42),f)
  }
  // Dark hanging signs across the platform, one in three bays.
  for(let i=1;i<piers.length;i+=3){
    const d=piers[i]+2.2,x=s*(middle+.1),w=2.6
    b.box('rubber',d,x,f+3.06,w,.42,.14,0x232527)
    for(const k of [-1,1])b.box('steel',d,x+k*w*.42,(f+3.27+roof)/2,.036,roof-f-3.27,.036,0x494b4c)
    b.face(labels.platform,d-.075,x,f+3.06,w-.12,.4,0)
    b.face(labels.platform,d+.075,x,f+3.06,w-.12,.4,Math.PI)
  }

  // Both ends close the platform with a dark wall and a glazed door.
  for(const d of [a,z]){
    const wide=d===(b.course.dir>0?z:a)?deep:back,door=e+1.25
    const slab=(x0:number,x1:number,y0:number,y1:number)=>b.box('base',d,s*(x0+x1)/2,(y0+y1)/2,x1-x0,y1-y0,.16,dark)
    slab(e+.2,door-.5,f,f+2.25);slab(door+.5,wide,f,f+2.25);slab(e+.2,wide,f+2.25,f+3.1)
    b.box('glass',d,s*door,f+1.1,.9,2.06,.05,0xb6c4c8)
    for(const k of [-.47,.47])b.box('steel',d,s*(door+k),f+1.11,.06,2.22,.1,0x55585a)
    b.box('light',d,s*(e+wide)/2,(f+3.1+roof)/2,wide-e,roof-f-3.1,.06,0xaeb7bb)
    for(let x=e+.6;x<wide;x+=1.2)b.box('steel',d,s*x,(f+3.1+roof)/2,.06,roof-f-3.1,.1,0x55585a)
  }

  // Estimated plain shell: the wall behind the train and the outer faces.
  run('base',a,z,[[far,ground],[far,roof]],0x77797a)
  run('base',a,z,[[far-.2,ground],[far-.2,roof+.5]],0xb9b7b0)
  run('base',lo,hi,[[back+.3,ground],[back+.3,sill]],0xb9b7b0)
  run('base',lo,hi,[[back+.3,head],[back+.3,roof+.5]],0xb9b7b0)
  run('base',u,v,[[deep+.2,ground],[deep+.2,f+3]],0xb9b7b0)
  run('base',a,z,[[far-.45,roof+.5],[back+.55,roof+.36]],0x6e7274)
  run('base',u,v,[[back+.5,roof+.36],[deep+.45,roof+.3]],0x6e7274)
  for(const d of [a,z])b.box('base',d,s*(far+back)/2,roof+.2,back-far+.6,.5,.2,0xb9b7b0)
  // The contact wire hangs straight from the slab inside the hall.
  const wire=b.course.line.train.wire
  if(wire)supports(a+2,z-2,d=>{
    b.box('steel',d,0,(wire+.24+roof)/2,.07,roof-wire-.24,.07,0x7e8283)
    b.pole('base',d,0,wire+.42,.07,.26,0x9a5b41)
  })
}

function seat(b:Batch,d:number,x:number,f:number){
  for(const o of [-1,0,1])b.box('paint',d,x+o*.15,f+.43,.14,.05,1.8,0x7a3f2c)
  for(const o of [-.88,.88]){
    for(const q of [-.21,.21])b.box('steel',d+o,x+q,f+.27,.05,.54,.05,0x9a9d9e)
    b.box('steel',d+o,x,f+.55,.47,.05,.05,0x9a9d9e)
  }
  b.face('shadow',d,x,f+.03,1.2,2.6,0,0xffffff,-HALF)
}

/** Blue square with a yellow figure for wheelchair users, painted behind the
 * studs of one door (#40244). Which door carries it is an estimate. */
export function wheelchairMark(b:Batch,d:number,edge:number,s:number,f:number){
  const h=f+.02,half=.45,mid=edge+s*1.45,yellow=0xc9a93c
  // u runs along the platform, v from the figure's feet up, away from the edge.
  const p=(u:number,v:number,lift=.004)=>b.coord(d+u,mid+s*v,h+lift)
  const box=(u:number,v:number,w:number,t:number,color:number,lift=.004)=>
    b.quad('base',p(u-w/2,v-t/2,lift),p(u+w/2,v-t/2,lift),p(u+w/2,v+t/2,lift),p(u-w/2,v+t/2,lift),color)
  box(0,0,2*half,2*half,yellow,0)
  box(0,0,2*half-.05,2*half-.05,0x3c5590,.002)
  const disc=(u:number,v:number,r:number,color:number,lift:number)=>{
    for(let i=0;i<4;i++){
      const at=(k:number)=>p(u+r*Math.cos(k*HALF/3+i*HALF),v+r*Math.sin(k*HALF/3+i*HALF),lift)
      b.quad('base',at(0),at(1),at(2),at(3),color)
      b.quad('base',p(u,v,lift),at(0),at(3),at(3),color)
    }
  }
  disc(.02,-.12,.2,yellow,.004);disc(.02,-.12,.14,0x3c5590,.006)
  disc(-.06,.29,.065,yellow,.008)
  box(-.05,.08,.09,.28,yellow,.008);box(.05,.02,.24,.07,yellow,.008);box(.17,-.13,.07,.28,yellow,.008)
}
