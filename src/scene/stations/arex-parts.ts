import {MeshBasicMaterial} from 'three'
import type {Course,Platform} from '../../course.ts'
import {HALF,PI,type Batch,type Shade} from '../geometry.ts'
import {daylight} from '../airport-stations.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'

export type Labels=ReturnType<typeof signs>
export type Shed={b:Batch;st:Platform;aprons:Apron[];labels:Labels;a:number;z:number;f:number;gap:number;anchor?:number;
  /** Where the origin of the model lies on another line, and which way it runs there. */
  seat?:{d:number;run:1|-1;x:number;turn:1|-1}}

// Lateral offsets of the station models are given for the airport-bound
// course. The return course sees the same buildings from the other end.
export const along=(s:Shed,t:number)=>s.seat?s.seat.d+t*s.seat.run:s.st.d+t*s.b.course.dir
export const across=(s:Shed,q:number)=>s.seat?s.seat.x+q*s.seat.turn:s.b.course.dir>0?q:(s.anchor??s.gap)-q
export const turnOf=(s:Shed)=>s.seat?.turn??s.b.course.dir

/** A straight member in the cross-section, with its depth kept vertical. */
export function beam(b:Batch,key:string,d:number,x:number,y:number,xx:number,yy:number,depth:number,length:number,color:number){
  b.box(key,d,(x+xx)/2,(y+yy)/2,Math.hypot(xx-x,yy-y),depth,length,color,0,0,xx===x?HALF:Math.atan((yy-y)/(xx-x)))
}

/** Door centres of the train standing at the stopping mark. */
export function doorways(c:Course,st:Platform){
  const {count,length,doors}=c.line.train,out:number[]=[]
  for(let i=0;i<count;i++)for(const dz of doors)out.push(st.d+c.halfTrain-(i+.5)*length-dz)
  return out.sort((a,b)=>a-b)
}

export function post(b:Batch,d:number,x:number,f:number,top:number,r:number,color:number,foot:number,plinth=.12){
  b.pole('paint',d,x,(f+top)/2,r,top-f,color)
  b.pole('paint',d,x,f+plinth/2,r+.012,plinth,foot)
  b.face('shadow',d,x,f+.03,r*7,r*9,0,0xffffff,-HALF)
}

// Granite blocks with a timber top stand in a row, one to a seat.
export function stools(b:Batch,d:number,x:number,f:number,count:number,wood:number){
  for(let i=0;i<count;i++){
    const at=d+(i-(count-1)/2)*1.02
    b.box('base',at,x,f+.2,.42,.4,.5,0xc3c1bb)
    b.box('paint',at,x,f+.425,.46,.05,.54,wood)
  }
}

/** A board across the platform, read from both ends. */
export function crossBoard(b:Batch,key:string,d:number,x:number,y:number,w:number,h:number,roof:number){
  b.box('paint',d,x,y,w+.09,h+.08,.15,0x22262b)
  for(const s of [-1,1]){
    b.face(key,d+s*.081,x,y,w,h,s>0?PI:0)
    b.box('steel',d,x+s*w*.36,(roof+y)/2,.036,roof-y,.036,0x33383c)
  }
}
/** Lit blue board naming the end of the line, with the arrow towards the
 * track on either face. k points from that track to the platform. Photos 1, 6257, 6509, 6514 and 43819. */
export function wayBoard({b,st,labels}:Shed,d:number,x:number,y:number,w:number,h:number,roof:number,k:number,own:boolean){
  b.box('paint',d,x,y,w+.09,h+.08,.15,0x2b3f66)
  const [right,left]=own?[labels.platform,labels.farPlatform??labels.platform]:
    [labels.backPlatform??labels.platform,labels.farBackPlatform??labels.platform]
  for(const e of [-1,1]){
    b.face(k*e*b.course.layoutSign(st.d)>0?right:left,d+e*.081,x,y,w,h,e>0?PI:0)
    b.box('steel',d,x+e*w*.36,(roof+y)/2,.036,roof-y,.036,0x33383c)
  }
}
/** The station name between two hangers, read from either platform edge. */
export function nameBoard(b:Batch,labels:Labels,st:Platform,d:number,x:number,y:number,roof:number){
  b.box('paint',d,x,y,.13,.7,3.05,0x1f2327)
  for(const s of [-1,1]){
    b.face(labels.nameFor(s===st.side),d,x+s*.072,y,2.96,.62,s*HALF)
    b.box('steel',d+s*1.1,x,(roof+y)/2,.036,roof-y,.036,0x33383c)
  }
}

export function ends(s:Shed){
  const {b,a,z,f}=s
  for(const {left,right} of s.aprons){
    const w=right-left,m=(left+right)/2
    for(const end of [a,z]){
      b.box('base',end,m,(f-.51)/2,w,f+.51,.16,0x777875)
      b.box('base',end,m,f-.085,w,.161,.18,0xc9ccc8)
      for(const h of [.42,.8,1.18])b.box('steel',end,m,f+h,w,.04,.04,0xb4babc)
      const n=Math.ceil(w/1.4)
      for(let j=0;j<=n;j++)b.box('steel',end,left+.043+j*(w-.086)/n,f+.6,.05,1.2,.05,0xa2a8aa)
    }
  }
}

/** Warning tiles in front of the screen doors, and dark bands in the floor. */
/** The studs at one door of the airport railway. The triangles stand between
 * the studs and the sill, the middle one with its back to the door: photos
 * 36893, 36891, 35963, 34187, 40821, 40372, 40832 and 36555. Magongnaru prints them
 * on the studs instead (#39347). */
export function doorStuds(b:Batch,d:number,at:(u:number)=>number,f:number,printed=false,color:Shade=0xffffff){
  const s=Math.sign(at(1)-at(0)),near=.62
  b.sweep('bumps',d-.9,d+.9,[[at(near),f+.014],[at(near+.3),f+.014]],color,.3,2,undefined,undefined,false,undefined,d)
  for(const o of [-.72,0,.72]){
    const q=d+o,foot=printed?o?near+.297:near+.003:o?near-.01:.34
    b.sweep('paint',q-.13,q+.13,[[0,f+.017],[(o?-s:s)*(printed?.13:.17),f+.017]],0x2d3034,1,.13,
      ()=>at(foot),undefined,false,t=>Math.max(0,1-Math.abs(t-q)/.13))
  }
}

export function paving(s:Shed,bands:number,color=0x5b5d5e){
  const {b,st,a,z,f}=s,doors=doorways(b.course,st)
  for(const {left,right,fence} of s.aprons){
    for(const side of [-1,1]){
      if(fence===side)continue
      const edge=side<0?left:right
      for(const d of doors)doorStuds(b,d,u=>edge-side*u,f)
    }
    // Unseo has a guide strip along the doors (photos 412 and 46909).
    if(st.stop.code==='A08')for(const side of [-1,1]){
      if(fence===side)continue
      const x=(side<0?left:right)-side*1.95
      b.sweep('ribs',a,z,[[x-.15,f+.012],[x+.15,f+.012]],0xffffff,.3)
    }
    if(!bands)continue
    const inset=.95,w=right-left-2*inset
    for(let d=a+bands/2;d<z;d+=bands)b.box('base',d,(left+right)/2,f+.004,w,.012,.42,color)
  }
}

// Paired luminaires on either side of a column.
export function lamps(b:Batch,d:number,x:number,y:number,reach:number){
  for(const s of [-1,1]){
    b.box('steel',d,x+s*reach/2,y+.09,reach,.05,.07,0xb7bec1)
    b.pole('paint',d,x+s*reach,y+.05,.17,.12,0xc6cccf)
    b.pole('lamp',d,x+s*reach,y-.03,.15,.04,0xf3f7fb)
  }
}

export type Point=[x:number,y:number]
/** Points of a barrel roof, from the left springing to the right one. */
export function barrel(centre:number,r:number,base:number,rise:number,power:number,n:number):Point[]{
  return Array.from({length:n+1},(_,i)=>{
    const t=Math.PI*(1-i/n),x=Math.cos(t),y=Math.sin(t)
    return [centre+r*Math.sign(x)*Math.abs(x)**(2/power),base+rise*Math.max(0,y)**(2/power)]
  })
}
/** Height of a barrel at one offset from its centre line. */
export const barrelHeight=(x:number,r:number,base:number,rise:number,power:number)=>
  base+rise*Math.max(0,1-Math.abs(x/r)**power)**(1/power)

export type Skin={glass?:boolean;light?:boolean;outer:number;inner:number}
// The underside of a roof only receives the brown light from the ground.
// Cool the lining and raise it to the grey of the photographs.
const cool=(c:number)=>Math.round((c>>16)*.82)<<16|Math.round((c>>8&255)*.935)<<8|c&255
/** Panels between the ribs. The lining hangs just inside the weather skin. */
export function shell(b:Batch,a:number,z:number,points:Point[],skin:(i:number)=>Skin|undefined,mid:Point,light=3.4){
  for(let i=1;i<points.length;i++){
    const s=skin(i-1)
    if(!s)continue
    const p=points[i-1],q=points[i]
    if(s.light)continue
    if(s.glass){b.sweep('glass',a,z,[p,q],s.outer);continue}
    const inset=([x,y]:Point):Point=>{
      const l=Math.hypot(mid[0]-x,mid[1]-y)||1
      return [x+(mid[0]-x)*.06/l,y+(mid[1]-y)*.06/l]
    }
    b.sweep('base',a,z,[p,q],s.outer)
    b.sweep('base',a,z,[[...inset(q),light],[...inset(p),light]],cool(s.inner))
  }
}
// Milky polycarbonate between the ribs. The airport stations change this
// light with the hour, and only instances share their material.
export function skylight(b:Batch,a:number,z:number,p:Point,q:Point,n:number){
  if(!b.kit.has(daylight))b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
  const l=(z-a)/n
  for(let i=0;i<n;i++)beam(b,daylight,a+(i+.5)*l,p[0],p[1],q[0],q[1],.03,l-.09,0xf6f0e4)
}
/** One rib that follows the same points, drop metres inside the skin. */
export function rib(b:Batch,d:number,points:Point[],mid:Point,drop:number,r:number,color:number,from=0,to=points.length-1){
  const at=([x,y]:Point)=>{
    const l=Math.hypot(mid[0]-x,mid[1]-y)||1
    return b.coord(d,x+(mid[0]-x)*drop/l,y+(mid[1]-y)*drop/l)
  }
  for(let i=from;i<to;i++)b.rod('paint',at(points[i]),at(points[i+1]),r,color,r<.13?2*r:0)
}
