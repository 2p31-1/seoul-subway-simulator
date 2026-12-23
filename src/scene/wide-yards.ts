import type {Course,Platform} from '../course.ts'
import {clamp,smoothstep} from '../lines.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {gapAt,sidingAt} from './way.ts'

// Suwon has four islands. Line 1 uses the outer two (#28003, #798). Between
// them are two low ones for the Gyeongbu line, with four roads (#29933).
// Offsets are from the road for Cheonan towards the west, read from the OSM
// tracks. t is in metres from the stopping centre away from Seoul.
const suwon:number[][]=[
  [-300,14.5,28.8,35.6,44.5],[-250,16.1,28.6,33.5,47.9],[-200,17.3,31.4,36.9,49.3],[-150,18.9,32.6,38.1,50.6],
  [-100,19.1,32.5,37.9,50],[-50,18.9,31.9,37.3,48.9],[0,18.8,31.4,36.8,47.9],[50,18.9,31.1,36.4,47],
  [100,19.1,31,36.2,46.3],[150,19.4,30.9,36,45.6],[200,19.6,30.8,35.9,45],[250,19.9,30.8,35.7,44.4],[300,20.2,30.7,35.6,43.7]
]
// Dujeong (#18861): three roads of the Gyeongbu line between the two islands,
// whose outer roads are 40 m apart.
const dujeong:number[][]=[
  [-150,15.8,20.5,23.8],[-100,15.9,20.7,23.9],[-50,15.5,20.5,24.1],[0,15.1,20.3,24],[50,15,20.2,24],[100,15,20.1,24.1],[150,15,20,24.2]
]
type Plan={
  roads:number[][]
  // Outer roads: the open-line spacing, the station's, and where it changes.
  open:number;gap:number;rise:[number,number];fall:[number,number]
}
const plans:Record<string,Plan>={
  P155:{roads:suwon,open:4.3,gap:64.2,rise:[-540,-195],fall:[290,760]},
  P168:{roads:dujeong,open:12.6,gap:40.7,rise:[-420,-110],fall:[130,520]}
}
// The two middle roads at Suwon are the Gyeongbu main line. South of the station they
// close up to the inner pair of the four-track line, every 25 m from 300 m.
// Distances from the player's own road: the nearer main road, then the other.
const throat={
  1:[[30.7,30.1,29.2,28,26.8,25.1,23.2,20.9,18.1,14.8,11.5,8.3,6.5,5.4,4.6],[35.6,35.1,34.2,33.2,31.9,30.4,28.6,26.5,24.1,21.7,19.1,16.7,14.7,13.2,12.1]],
  [-1]:[[28.6,27.6,26,24.1,22,19.8,17.6,15.5,13.3,11.1,9.1,7.4,6.2,5.5,5.1],[33.5,32.5,31.1,29.3,27.1,25.1,23,21,19.3,18,16.7,15.8,14.4,13.3,13.1]]
} as const
const joined=650
const first=suwon[0][0],last=suwon.at(-1)![0]
// The low platforms. Their length is an estimate for the longest trains.
const from=-170,to=215,height=.5,rim=1.72

const planOf=(c:Course,st:Platform)=>c.line.code.startsWith('K1')?plans[st.stop.code]:undefined

/** Distance between the two Line 1 roads near a station with other roads in
 * between. */
export function wideSpread(c:Course,st:Platform,d:number){
  const plan=planOf(c,st)
  if(!plan)return
  const t=(d-st.d)*c.dir
  return plan.open+(plan.gap-plan.open)*smoothstep(...plan.rise,t)*(1-smoothstep(...plan.fall,t))
}
const mapped=({roads}:Plan,t:number,n:number)=>{
  const u=clamp((t-roads[0][0])/50,0,roads.length-1),k=Math.min(roads.length-2,Math.floor(u))
  return roads[k][n]+(roads[k+1][n]-roads[k][n])*(u-k)
}
/** One of the roads in between, from 1 in the east, in the player's frame. All
 * of them keep clear of the inner roads of the two islands. */
export function wideRoad(c:Course,st:Platform,d:number,n:number){
  const plan=planOf(c,st)!,t=(d-st.d)*c.dir,gap=gapAt(c,d),inner=sidingAt(c,d)+4.3
  const at=(n:number)=>clamp(mapped(plan,t,n),inner,gap-inner)
  let x=at(n)
  // Three roads: the middle one is centred along the platforms.
  if(n===2&&plan.roads===dujeong)x+=((at(1)+at(3))/2-x)*(1-smoothstep(112,150,Math.abs(t)))
  return c.dir===1?x:gap-x
}

const inThroat=(c:Course,t:number,far:number)=>{
  const row=throat[c.dir][far],u=clamp((t-last)/25,0,row.length-1),k=Math.min(row.length-2,Math.floor(u))
  return row[k]+(row[k+1]-row[k])*(u-k)
}
/** The main road for one direction, or nothing where it is not modelled. */
export function suwonMain(c:Course,st:Platform,d:number,down:boolean){
  const t=(d-st.d)*c.dir,near=down===(c.dir===1),inner=sidingAt(c,d)
  if(t<first)return
  const join=near?inner:gapAt(c,d)-inner
  if(t>=joined)return join
  if(t<=last-30)return wideRoad(c,st,d,down?2:3)
  const x=inThroat(c,t,near?0:1)
  if(t<last)return wideRoad(c,st,d,down?2:3)*(last-t)/30+x*(1-(last-t)/30)
  return x+(join-x)*smoothstep(joined-90,joined,t)
}

const cache=new WeakMap<Course,Platform[]>()
function locate(c:Course,x:number,z:number){
  let near=cache.get(c)
  if(!near)cache.set(c,near=c.stations.filter(st=>planOf(c,st)))
  const st=near.find(st=>(x-st.stop.x)**2+(z-st.stop.y)**2<760**2)
  if(!st)return
  let d=st.d,p=c.frame(d)
  for(let i=0;i<4;i++){
    d+=(x-p.x)*p.dx+(z-p.z)*p.dz
    p=c.frame(d)
  }
  return {st,plan:planOf(c,st)!,d,t:(d-st.d)*c.dir,p,x:(z-p.z)*p.dx-(x-p.x)*p.dz}
}
/** A mapped side track between the Line 1 roads. The Gyeongbu roads stay and
 * the rest give way to the modelled sidings. */
export function wideRow(c:Course,row:number[]):{row:number[];own:boolean}|null{
  const at=locate(c,(row[0]+row[2])/2,(row[1]+row[3])/2)
  if(at?.st.stop.code==='P155'&&at.t>last&&at.t<joined){
    const inner=sidingAt(c,at.d),near=at.x-inner,far=gapAt(c,at.d)-inner-at.x
    const own=[0,1].some(n=>Math.abs(inThroat(c,at.t,n)-at.x)<1.1)&&Math.min(near,far)>1.5
    return {row,own}
  }
  if(!at||at.t<at.plan.roads[0][0]||at.t>at.plan.roads.at(-1)![0])return {row,own:false}
  const {plan}=at,gap=gapAt(c,at.d),q=c.dir===1?at.x:gap-at.x
  if(q<2.6||q>gap-2.6)return {row,own:false}
  const n=plan.roads[0].findIndex((_,n)=>n>0&&Math.abs(mapped(plan,at.t,n)-q)<1.3)
  if(n<0)return null
  const ends=[0,2].flatMap(i=>{
    const e=locate(c,row[i],row[i+1])!,x=mapped(plan,e.t,n)
    const move=wideRoad(c,e.st,e.d,n)-(c.dir===1?x:gapAt(c,e.d)-x)
    return [row[i]-move*e.p.dz,row[i+1]+move*e.p.dx]
  })
  return {row:[...ends,...row.slice(4)],own:true}
}
/** On one of the low platforms, with some room for a mast. */
export function onSuwonIsland(c:Course,x:number,z:number,room=.4){
  const at=locate(c,x,z)
  if(at?.st.stop.code!=='P155'||at.t<from-room||at.t>to+room)return false
  return [1,3].some(n=>{
    const a=wideRoad(c,at.st,at.d,n),b=wideRoad(c,at.st,at.d,n+1)
    return at.x>Math.min(a,b)+1.2-room&&at.x<Math.max(a,b)-1.2+room
  })
}

export function wideYards(b:Batch,a:number,z:number){
  const c=b.course
  for(const st of c.stations){
    const plan=planOf(c,st)
    if(!plan)continue
    // Ballast between the roads, where the plain between two banks would show.
    const [from,to]=[plan.roads[0][0]-30,plan.roads.at(-1)![0]+60].map(t=>st.d+c.dir*t)
    const s=Math.max(a,Math.min(from,to)),e=Math.min(z,Math.max(from,to)),half=plan.gap/2-1.5
    if(e-s>.05)b.sweep('stone',s,e,[[-half,-.6],[half,-.6]],0xa8a29a,2.2,4,d=>gapAt(c,d)/2,undefined,false,d=>(gapAt(c,d)/2-1.5)/half)
    if(st.stop.code==='P155')lowPlatforms(b,st,a,z)
  }
}
function lowPlatforms(b:Batch,st:Platform,a:number,z:number){
  const c=b.course
  const span=(p:number,q:number):[number,number]=>{
    const u=st.d+c.dir*p,v=st.d+c.dir*q
    return [Math.max(a,Math.min(u,v)),Math.min(z,Math.max(u,v))]
  }
  const [p,q]=span(from,to)
  if(q-p<.05)return
  const hall=span(-161,-57),steps=4
  for(const n of [1,3]){
    const axis=(d:number)=>(wideRoad(c,st,d,n)+wideRoad(c,st,d,n+1))/2
    const half=(d:number)=>Math.abs(wideRoad(c,st,d,n+1)-wideRoad(c,st,d,n))/2-rim
    b.sweep('cement',p,q,[[-1,-.6],[-1,height-.1],[1,height-.1],[1,-.6]],0x9a958b,.5,steps,axis,undefined,false,half)
    b.sweep('paving-open',p,q,[[-4.4,height-.1],[-4.4,height],[4.4,height],[4.4,height-.1]],0x8f8d88,2.1,steps,axis,undefined,false,d=>half(d)/4.4)
    for(const side of [-1,1]){
      const edge=(d:number)=>axis(d)+side*half(d)
      b.sweep('paint',p,q,[[-side*.02-.06,height+.012],[-side*.02+.06,height+.012]],0xe2ded2,1,steps,edge)
      b.sweep('bumps',p,q,[[-side*.95-.15,height+.014],[-side*.95+.15,height+.014]],0xffffff,.6,steps,edge)
    }
    // A pitched roof on one row of square posts, white over a cyan foot as on
    // the Line 1 island beside it. The hall covers the rest.
    for(const [u,v] of clip([p,q],hall)){
      const w=(d:number)=>half(d)-.25
      const sheet=(h:number,k=1):ProfilePoint[]=>[[-1,4.32+h,k],[0,4.92+h,k],[1,4.32+h,k]]
      b.sweep('roof-deck',u,v,sheet(0,2.2),0x8d9190,.8,steps,axis,undefined,false,w)
      b.sweep('base',u,v,sheet(.09),0x87a5b3,1,steps,axis,undefined,false,w)
      for(const side of [-1,1]){
        const edge=(d:number)=>axis(d)+side*w(d),tube=(d:number)=>axis(d)+side*w(d)*.6
        b.sweep('paint',u,v,[[-.03,4.18],[-.03,4.5],[.03,4.5],[.03,4.18]],0x6f8f9f,1,steps,edge)
        b.sweep('lamp',u,v,[[-.05,4.42],[-.05,4.38],[.05,4.38],[.05,4.42]],0xdce8f9,1,steps,tube)
      }
    }
    const lo=st.d+c.dir*from,pitch=9.6
    for(let i=0;i<=Math.floor((to-from-3)/pitch);i++){
      const d=lo+c.dir*(1.5+i*pitch)
      if(d<p||d>=q)continue
      const under=d>=hall[0]&&d<hall[1],x=axis(d),top=under?6.2:4.8
      b.box('base',d,x,(top+height)/2,.52,top-height,.52,0xdfe0dc)
      b.box('paint',d,x,height+.55,.54,1.1,.54,0x4fb5c0)
      b.box('rubber',d,x,height+.07,.56,.14,.56,0x2b2d2e)
      if(under)b.box('lamp',d,x+1.2,5,.15,.05,1.3,0xdce8f9)
      else b.box('paint',d,x,4.3,half(d)*2-.6,.16,.14,0x9aa4a6)
      if(i%3===1){
        b.box('base',d+c.dir*3,x,height+.43,.45,.07,1.8,0x995e32)
        b.box('steel',d+c.dir*3,x,height+.2,.3,.4,1.5,0x3f4344)
      }
    }
  }
}
function clip([a,z]:[number,number],[p,q]:[number,number]){
  const out:[number,number][]=[]
  if(q<=p||q<=a||p>=z)return [[a,z]] as [number,number][]
  if(p-a>.05)out.push([a,p])
  if(z-q>.05)out.push([q,z])
  return out
}
