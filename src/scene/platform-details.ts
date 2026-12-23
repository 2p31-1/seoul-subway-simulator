import {type Batch} from './geometry.ts'
import type {Survey} from './station-survey.ts'
import data from '../../native/metal/src/port/data/platform-details.json' with {type:'json'}

type Paint='postColor'|'exitPostColor'|'base'|'band'|'tile'|'floor'|'bench'|'beam'|'ceiling'|'guide'|'tiled'
type Details={
  baseHeight?:number
  benchSeatCount?:number
  forest?:boolean
  lights?:Survey['lights']
}
type Observation=Details & Partial<Record<Paint,string>> & {
  route:string
  id:string
  dir:number
  post?:'round'|'square'
}
// `tiled` clads round columns in small tiles with two hoops of this colour.
// Beside the stairs the two colours change places.
export type PlatformDetails=Readonly<Details & Partial<Record<Paint,number>> & {round?:boolean}>

// Direction zero contains only details verified for the shared structure.
// Never mirror a one-sided observation onto the opposite platform.
const details=new Map<string,PlatformDetails>()
for(const {route,id,dir,post,baseHeight,benchSeatCount,forest,lights,...paint} of data as Observation[]){
  const row:PlatformDetails={
    ...Object.fromEntries(Object.entries(paint).map(([key,value])=>[key,parseInt(value.slice(1),16)])),
    ...(post!==undefined&&{round:post==='round'}),
    ...(baseHeight!==undefined&&{baseHeight}),
    ...(benchSeatCount!==undefined&&{benchSeatCount}),
    ...(lights&&{lights}),
    ...(forest!==undefined&&{forest})
  }
  details.set(route+'/'+id+'/'+dir,row)
}
const empty:PlatformDetails={}
export function platformDetails(route:string,id:string,dir:number):PlatformDetails{
  const station=route+'/'+id+'/'
  const common=details.get(station+'0')
  const specific=dir?details.get(station+dir):undefined
  return specific&&common?{...common,...specific}:specific??common??empty
}

// An original plum branch in relief for Yangjae Citizen's Forest.
// The polished strips and tree occupy a poster bay, clear of station signs.
export function forestBay(b:Batch,d:number,x:number,s:number,f:number,flip:number){
  const at=(u:number)=>d+flip*u
  b.box('base',d,x+s*.052,f+1.61,.046,3.12,4.58,0xedece6)
  // Vary the width of each stroke on the wall plane. The raised silver
  // reeds are a new pattern over the reflective cladding.
  const stroke=(u:number,v:number,z:number,y:number,w:number,color:number,depth:number)=>{
    const length=Math.hypot(z-u,y-v)
    const dx=(y-v)*w/(2*length),dy=(u-z)*w/(2*length)
    const p=(u:number,v:number)=>b.coord(at(u),x+s*depth,f+v)
    b.quad('base',p(u+dx,v+dy),p(z+dx*.42,y+dy*.42),p(z-dx*.42,y-dy*.42),p(u-dx,v-dy),color)
  }
  for(let i=0;i<6;i++){
    const h=[1.18,1.62,2.07,1.78,2.26,1.91][i],q=-1.91+.275*i
    b.box('steel',at(q),x+s*.089,f+2.97-h/2,.023,h,.266,i%2?0x91908c:0x85837f)
    b.box('chrome',at(q-.109),x+s*.104,f+2.97-h/2,.009,h,.025,0xdfdbcf)
    const bottom=3.08-h
    stroke(q-.03,bottom,q+.032,2.83,.031,0xe8e5de,.117)
    for(let j=0;j<4;j++){
      const y=bottom+j*(h-.51)/4,u=q-.03+j*.012
      stroke(u,y,u+(j%2?.093:-.084),y+.17,.055,0xdcdad3,.122)
    }
  }
  const line=(u:number,v:number,z:number,y:number,w:number)=>stroke(u,v,z,y,w,0x302f2c,.095)
  line(1.88,.1,1.61,.75,.122)
  line(1.61,.75,1.77,1.36,.106)
  line(1.77,1.36,.91,1.75,.091)
  line(.91,1.75,.68,2.26,.073)
  line(.68,2.26,-.01,2.62,.044)
  line(.91,1.75,.41,1.38,.054)
  line(.41,1.38,-.29,1.31,.028)
  line(1.77,1.36,1.96,2.19,.064)
  line(1.96,2.19,1.67,2.78,.037)
  // Five petals cut in two tones. Keep the edges clear of the mirror.
  for(const [u,v,r] of [[.73,2.27,.18],[.04,2.64,.10],[.44,1.37,.19],[1.87,2.11,.14],[1.59,2.78,.11]]){
    for(let i=0;i<5;i++){
      const t=i*2*Math.PI/5
      const p=(radius:number,angle:number)=>b.coord(at(u+r*radius*Math.sin(t+angle)),x+s*.118,f+v+r*radius*Math.cos(t+angle))
      const color=0x393736
      b.quad('base',p(.08,0),p(.91,-.41),p(.93,-.32),p(.21,0),color)
      b.quad('base',p(.91,-.41),p(1.23,-.15),p(1.14,-.12),p(.93,-.32),color)
      b.quad('base',p(1.23,-.15),p(1.09,.38),p(1.03,.29),p(1.14,-.12),color)
      b.quad('base',p(1.09,.38),p(.08,0),p(.21,0),p(1.03,.29),color)
    }
    b.box('paint',at(u),x+s*.145,f+v,.012,r*.43,r*.43,0x99775b)
  }
}
