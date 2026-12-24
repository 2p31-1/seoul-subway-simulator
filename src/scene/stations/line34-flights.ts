import type {Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'

// Walls beside the stairs of the ticket halls of Lines 3 and 4, read from the
// photographs listed in docs/seoul-concourse.md. They were taken at different
// stairs of a station, so the choice of flight and all sizes are estimates.

/** One flight to the street: its side walls, the hall floor `y` and the end. */
export type Way={l:number,r:number,z:number,end:number,top:number}
type Room={y:number,ways?:readonly Way[]}
type Wall=(b:Batch,x:number,s:number,w:Span)=>void
/** Height of the treads and of the climbing ceiling at a distance. */
type Span={z:number,end:number,y:number,up:number,tread:(d:number)=>number,lid:(d:number)=>number}
const head=2.44,first=.6,last=1.1
export function span(w:Way,y:number):Span{
  const up=w.top-2.48,run=Math.max(.01,w.end-w.z-first-last)
  const tread=(d:number)=>y+(up-y)*Math.min(1,Math.max(0,(d-w.z-first)/run))
  return {z:w.z,end:w.end,y,up,tread,lid:d=>tread(d)+head}
}
const cover=(b:Batch,key:string,x:number,s:number,u:number,v:number,low:(d:number)=>number,high:(d:number)=>number,color:number,tile=1)=>
  b.sweep(key,u,v,[[x+s*.007,0],[x+s*.007,1]],color,tile,.6,undefined,undefined,false,undefined,0,(d,_x,k)=>low(d)+(high(d)-low(d))*k)
/** Bands that climb with the treads, `at` above them. */
const climb=(rows:readonly (readonly [at:number,deep:number,color:number])[]):Wall=>(b,x,s,w)=>{
  for(const [at,deep,color] of rows)cover(b,'paint',x,s,w.z,w.end,d=>w.tread(d)+at-deep/2,d=>w.tread(d)+at+deep/2,color)
}
/** Level courses all the way up the wall, cut by the treads and the ceiling. */
const courses=(every:number,deep:number,colors:readonly number[],from=every/2):Wall=>(b,x,s,w)=>{
  const slope=(w.up-w.y)/Math.max(.01,w.end-w.z-first-last)
  for(let i=0;w.y+from+i*every+deep/2<w.up+head;i++){
    const h=w.y+from+i*every,at=(rel:number)=>w.z+first+rel/slope
    // Below the ceiling of the lower landing the course starts at the hall.
    const u=h+deep/2<=w.y+head?w.z:at(h+deep/2-w.y-head),v=h-deep/2>=w.up?w.end:at(h-deep/2-w.y)
    if(v-u>.15)cover(b,'paint',x,s,u,v,()=>h-deep/2,()=>h+deep/2,colors[i%colors.length])
  }
}
/** Upright stripes from the treads to the ceiling. */
const uprights=(every:number,wide:number,color:number,key='paint'):Wall=>(b,x,s,w)=>{
  for(let d=w.z+.5;d+wide<w.end;d+=every)cover(b,key,x,s,d,d+wide,w.tread,w.lid,color)
}
/** Single tiles of other colours, thrown over the wall in a fixed order. */
const loose=(wide:number,high:number,share:number,colors:readonly number[]):Wall=>(b,x,s,w)=>{
  const n=Math.floor((w.end-w.z)/wide)
  for(let i=0;i<n;i++)for(let j=0;j*high<w.up+head-w.y;j++){
    const d=w.z+(i+.5)*wide,h=w.y+(j+.5)*high,k=(i*37+j*61+(i*j)%11*7)%100
    if(k>=share||h-high/2<Math.max(w.tread(d-wide/2),w.tread(d+wide/2))||h+high/2>w.lid(d-wide/2))continue
    b.face('paint',d,x+s*.007,h,wide-.012,high-.012,s*Math.PI/2,colors[(i*3+j*5+k)%colors.length])
  }
}
/** The whole wall in another material. */
const lined=(key:keyof typeof finishPitch,color:number):Wall=>(b,x,s,w)=>cover(b,key,x,s,w.z,w.end,w.tread,w.lid,color,finishPitch[key])
/** Open diamonds one above the other, a step apart. */
const diamond=(size:number,color:number,inner:number):Wall=>(b,x,s,w)=>{
  const d=(w.z+w.end)/2,h=w.tread(d)+head/2+.05
  for(const [q,c,o] of [[size,color,.008],[size*.5,inner,.012]] as const){
    const at=(u:number,v:number)=>b.coord(d+u*q,x+s*o,h+v*q)
    const p=[at(-1,0),at(0,1),at(1,0),at(0,-1)] as const
    b.quad('paint',p[0],p[1],p[2],p[3],c);b.quad('paint',p[3],p[2],p[1],p[0],c)
  }
}
/** Arrow of large panels that points along the way (Dongdaemun History and Culture Park). */
const chevron=(color:number):Wall=>(b,x,s,w)=>{
  const u=w.z+.35,low=w.y+.15,high=w.y+2.3,mid=(low+high)/2,wide=.75,lean=.55
  for(const [h0,h1,d0,d1] of [[low,mid,0,lean],[mid,high,lean,0]] as const){
    const at=(d:number,h:number)=>b.coord(d,x+s*.008,h),p=[at(u+d0,h0),at(u+d1,h1),at(u+d1+wide,h1),at(u+d0+wide,h0)] as const
    b.quad('paint',p[0],p[1],p[2],p[3],color);b.quad('paint',p[3],p[2],p[1],p[0],color)
  }
}
/** Painted tubes in place of one handrail. */
const tubes=(color:number):Wall=>(b,x,s,w)=>{
  const a=w.z+first,e=w.end-last
  for(const at of [.35,.55,.75,.95])b.rod('paint',b.coord(a,x+s*.08,w.tread(a)+at),b.coord(e,x+s*.08,w.tread(e)+at),.045,color)
}

const walls:Readonly<Record<string,readonly Wall[]>>={
  // Madu: brown courses on pale yellow tiles (#31106).
  'K3/312':[courses(.62,.16,[0x9a5a3e,0x9a5a3e,0x3f5a48],1.05)],
  // Hwajeong: a green band turns down with the stairs (#31096).
  'K3/315':[climb([[1.75,.2,0x4f9c86]])],
  'K3/316':[climb([[1.2,.12,0x8d8f90]])],
  // Bulgwang: ochre and yellow tiles with suns, here without the drawing (#41554).
  'K3/322':[loose(.4,.4,9,[0xb8773a,0xcbb267])],
  // Hongje: brown courses (#31422).
  'K3/324':[courses(.6,.2,[0x96664c],.55)],
  // Anguk and Dongguk University: brick (#27329, #31636).
  'K3/328':[lined('wall-brick',0x8a5140)],'K3/332':[lined('wall-brick',0x7d4a3f)],
  // Euljiro 3-ga: an orange band on edge beside the treads (#31646).
  'K3/330':[climb([[.95,.36,0xc9713f]])],
  // Apgujeong and Jamwon: two bands step down with the stairs (#32511, #32507).
  'K3/336':[climb([[1.1,.2,0xcf9d88],[1.75,.2,0xcf9d88]])],
  'K3/338':[climb([[1.25,.2,0xa97560],[1.62,.2,0xc79f8e]])],
  // Nambu Terminal: grey diamond in pink tiles (#32068).
  'K3/341':[diamond(.85,0xa3a09a,0xe3cdbf)],
  // Jinjeop: short black dashes on edge (#23526).
  'K4/405':[loose(.12,.52,7,[0x2f3134])],
  // Onam: upright lines of light (#32447).
  'K4/406':[uprights(2.4,.045,0xbfeef5,'lamp')],
  // Mia: sky blue tubes beside the stairs (#32140).
  'K4/415':[tubes(0x4f9fbf)],
  // Miasageori: brown stripes on edge (#32136).
  'K4/416':[uprights(1.1,.3,0xc08f70)],
  // Hansung University: tan courses in pairs (#32125).
  'K4/419':[courses(.4,.18,[0xc7a27c],.9)],
  'K4/422':[chevron(0x2a8fd0)],
  // Chungmuro: sky blue bands climb with the stairs (#18869).
  'K4/423':[climb([[.85,.12,0x5aa9c4],[1.15,.12,0x5aa9c4],[1.9,.12,0x5aa9c4]])],
  // Sookmyung: brown lines both ways (#32674).
  'K4/427':[uprights(1.7,.1,0xa48872),courses(1.2,.1,[0xa48872],.95)],
  // Ichon: brown bricks among white ones (#29908).
  'K4/430':[loose(.24,.12,26,[0xc49a78,0xb98d6c]),climb([[1.95,.2,0x4aa3d0]])],
  // Dongjak: two yellow bands (#35207).
  'K4/431':[climb([[1.35,.16,0xd9b13c],[1.65,.16,0xd9b13c]])],
  // Chongshin University: a sky blue line on white panels (#25176).
  'K4/432':[climb([[1.5,.2,0x3f9fd0]])],
  // Seoul Racecourse Park: dark red courses (#42177).
  'K4/436':[courses(.7,.12,[0x8c4a56],1.1)],
  // Gwacheon: pink bands climb between green tiles (#27226).
  'K4/438':[climb([[.8,.16,0xcf9f98],[1.45,.16,0xcf9f98],[2.1,.16,0xcf9f98]])],
  // Government Complex: green, orange and brown tiles thrown together (#46204, #27166).
  'K4/439':[loose(.2,.2,24,[0x7f9a6a,0xc98a55,0xa0563f,0xd9c08f])],
  // Indeogwon: brick (#46758).
  'K4/440':[lined('wall-brick',0x8a5446)],
  // Beomgye: orange squares (#25375).
  'K4/442':[loose(.4,.2,16,[0xd9925a])]
}
export const flightWallKeys=Object.keys(walls)
export function flightWalls(b:Batch,station:string,{y,ways}:Room){
  for(const way of ways??[]){
    const w=span(way,y)
    if(w.end-w.z<1.6||w.up<w.y)continue
    for(const [x,s] of [[way.l,1],[way.r,-1]] as const)for(const wall of walls[station]??[])wall(b,x,s,w)
  }
}
