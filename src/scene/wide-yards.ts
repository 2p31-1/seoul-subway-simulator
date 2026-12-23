import type {Course,Platform} from '../course.ts'
import {clamp,smoothstep} from '../lines.ts'
import type {Apron} from './openStation.ts'
import {random,type Batch,type ProfilePoint} from './geometry.ts'
import {tree} from './seoul-facades.ts'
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
// Byeongjeom (#800, #29204): the two main roads pass between the islands, whose
// outer roads are 37 m apart.
const byeongjeom:number[][]=[[-150,13.4,18],[-100,14.5,19.2],[-50,15.2,19.9],[0,15.2,20],[50,15.1,20],[100,15,20],[150,14.2,19.3]]
type Plan={
  roads:number[][]
  // Outer roads: the open-line spacing, the station's, and where it changes.
  open:number;gap:number;rise:[number,number];fall:[number,number]
}
const plans:Record<string,Plan>={
  P155:{roads:suwon,open:4.3,gap:64.2,rise:[-540,-195],fall:[290,760]},
  P157:{roads:byeongjeom,open:4.3,gap:37.1,rise:[-420,-110],fall:[150,540]},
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

// Osan, Seojeongni, Pyeongtaek and Seonghwan have two high islands for Line 1
// and two low ones in between (#20279, #24952, #24564, #46927). The routes in
// OSM run on the inner faces, platforms 2 and 7, beside the low islands. The
// outer faces belong to loops, which are mapped side tracks here.
type Four={
  // From the Line 1 road to the Gyeongbu road beyond the low island.
  near:number
  // To the loop beyond the high island, for trains leaving Seoul and back.
  loops:[number,number]
  // Mapped distances every 50 m from -250: that loop, the opposite Line 1
  // road, and the loop beyond it.
  mapped:number[][]
  paving:number
}
const fours:Record<string,Four>={
  P160:{near:8.35,loops:[11.2,10],paving:0x847570,mapped:[[8.9,13,7.8],[10,16.1,9.1],[10.6,17.4,9.5],[11.2,18.7,9.8],[11.8,19.8,10.1],
    [11.4,20.9,10.6],[11.2,21.8,10],[11,22.9,9.1],[10.6,23.8,8.4],[9.5,21.8,9.7],[6.6,20.5,10.3]]},
  P163:{near:7.7,loops:[11.9,12.5],paving:0x9a8d72,mapped:[[10.1,15.8,9.3],[12.4,17.5,12.3],[12.4,19.5,11.8],[11.6,20.3,11.9],[11.7,20.1,12.2],
    [11.8,19.7,12.5],[12,19.5,12.7],[12.2,19.1,13],[12.4,17.3,10.4],[9,15.2,7.9],[4.7,14,4.7]]},
  P165:{near:10.75,loops:[11.2,10.2],paving:0x74706c,mapped:[[6.7,16.1,8.6],[8.8,20.3,9.6],[10.5,23.5,10.6],[10.9,24.1,10.9],[11.2,24.7,10.6],
    [11.3,25.5,10.2],[11.4,26.2,9.9],[11.2,26.8,9.6],[10.5,27,10.2],[9.8,27.4,10.1],[10.5,26.5,9.4]]},
  P166:{near:9.65,loops:[9.5,9.8],paving:0x7d7a76,mapped:[[7.8,17.8,8.9],[9.6,19.9,11],[9.9,21.9,10.5],[9.5,23.4,9.9],[9.5,23.4,9.9],
    [9.4,23.6,9.8],[9.4,23.7,9.7],[9.4,23.8,9.6],[9.5,23.8,9.6],[9.6,23.7,9.1],[10,23.1,8.9]]}
}
const fourOf=(c:Course,st:Platform)=>c.line.code.startsWith('K1')&&!st.absent?fours[st.stop.code]:undefined
/** Distance to the Gyeongbu road next to the player's, for scaling the usual one. */
export const nearRoad=(c:Course,st:Platform)=>fourOf(c,st)?.near??4.15
/** The high islands, with the player's road at the right-hand face of the first. */
export function fourAprons(c:Course,st:Platform):Apron[]|undefined{
  const plan=fourOf(c,st)
  if(!plan)return
  const e=st.edge,gap=gapAt(c,st.d),[own,far]=c.dir===1?plan.loops:[plan.loops[1],plan.loops[0]]
  return [{left:e-own,right:-e,fence:0},{left:gap+e,right:gap+far-e,fence:0}]
}
const fade=(t:number)=>1-smoothstep(129,269,Math.abs(t))
// Hwaseo (#797, #46459): a disused platform between the two Gyeongbu roads,
// now a bed of grass and round shrubs. The Line 1 roads are 21 m apart.
const garden={code:'P154',gap:21.1,open:12.6,from:-112,to:140}

// Cheonan (#25340, #27916, #27933): two low islands for the Gyeongbu line east of
// the Line 1 ones. Offsets of their four roads from the road for Sinchang, and
// that of the opposite Line 1 road, read from the OSM tracks every 50 m.
const cheonan:number[][]=[
  [-150,-35.5,-46,-50.8,-62,32.1],[-100,-35.8,-46.3,-50.6,-62.2,32.1],[-50,-35.9,-46.1,-50.3,-62.4,32.1],[0,-35.5,-45.9,-49.9,-62.8,32.4],
  [50,-34.9,-45.6,-49.9,-62.8,32.3],[100,-34.6,-45.5,-50,-62.5,32.1],[150,-34.4,-45.5,-50.1,-62.3,31.7]
]
const beside=(c:Course,st:Platform)=>c.line.code.startsWith('K1')&&st.stop.code==='P169'&&!st.absent
function besideRoad(c:Course,st:Platform,d:number,n:number){
  const t=(d-st.d)*c.dir,u=clamp((t+150)/50,0,6),k=Math.min(5,Math.floor(u))
  const at=(n:number)=>cheonan[k][n]+(cheonan[k+1][n]-cheonan[k][n])*(u-k)
  return c.dir===1?at(n):at(5)-at(n)
}
/** Distance between the two Line 1 roads near a station with other roads in
 * between. */
export function wideSpread(c:Course,st:Platform,d:number){
  const plan=planOf(c,st),t=(d-st.d)*c.dir
  if(st.stop.code===garden.code&&c.line.code.startsWith('K1'))return garden.open+(garden.gap-garden.open)*(1-smoothstep(150,360,Math.abs(t)))
  if(!plan)return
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
  // Two roads leave each other room where the islands are drawn wider than mapped.
  const pair=plan.roads[0].length===3
  const at=(n:number)=>pair?clamp(mapped(plan,t,n),inner+(n-1)*4.2,gap-inner-(2-n)*4.2):clamp(mapped(plan,t,n),inner,gap-inner)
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
  if(!near)cache.set(c,near=c.stations.filter(st=>planOf(c,st)??fourOf(c,st)))
  const st=near.find(st=>(x-st.stop.x)**2+(z-st.stop.y)**2<760**2)
  if(!st)return
  let d=st.d,p=c.frame(d)
  for(let i=0;i<4;i++){
    d+=(x-p.x)*p.dx+(z-p.z)*p.dz
    p=c.frame(d)
  }
  return {st,plan:planOf(c,st)!,four:fourOf(c,st),d,t:(d-st.d)*c.dir,p,x:(z-p.z)*p.dx-(x-p.x)*p.dz}
}
/** A mapped side track between the Line 1 roads. The Gyeongbu roads stay and
 * the rest give way to the modelled sidings. */
export function wideRow(c:Course,row:number[]):{row:number[];own:boolean}|null{
  const at=locate(c,(row[0]+row[2])/2,(row[1]+row[3])/2)
  if(at?.four)return fourRow(c,row,at.four,at)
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
// The loops follow the high islands, which are drawn straight and evenly wide.
function fourRow(c:Course,row:number[],plan:Four,at:{t:number;x:number}):{row:number[];own:boolean}|null{
  if(Math.abs(at.t)>=250)return {row,own:false}
  const read=(t:number)=>{
    const u=clamp((t+250)/50,0,10),k=Math.min(9,Math.floor(u))
    const [l,m,r]=plan.mapped[k].map((v,i)=>v+(plan.mapped[k+1][i]-v)*(u-k))
    return c.dir===1?[l,m,r]:[r,m,l]
  }
  const [,across]=read(at.t)
  if(at.x>-2.6&&at.x<across+2.6)return Math.abs(at.t)<170?null:{row,own:false}
  const [own,far]=c.dir===1?plan.loops:[plan.loops[1],plan.loops[0]]
  const ends=[0,2].flatMap(i=>{
    const e=locate(c,row[i],row[i+1])
    if(!e)return [row[i],row[i+1]]
    const [l,m,r]=read(e.t),gap=4.3+2*plan.near
    // The loop itself goes exactly to its place, and roads beyond it keep
    // their distance from it.
    const from=at.x<0?-l:m+r,to=at.x<0?-own:gap+far
    const move=fade(e.t)*(Math.abs(e.x-from)<1.3?to-e.x:to-from)
    return [row[i]-move*e.p.dz,row[i+1]+move*e.p.dx]
  })
  return {row:[...ends,...row.slice(4)],own:Math.abs(at.t)<170}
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

type Low={wrap?:boolean;from:number;to:number;hall?:[number,number];paving:number;green:boolean;axis:(d:number)=>number;half:(d:number)=>number}
export function wideYards(b:Batch,a:number,z:number){
  const c=b.course
  for(const st of c.stations){
    const plan=planOf(c,st),four=fourOf(c,st)
    if(four)fourYard(b,st,four,a,z)
    if(st.stop.code===garden.code&&c.line.code.startsWith('K1')&&!st.absent)shrubBed(b,st,a,z)
    if(beside(c,st))for(const n of [1,3])lowPlatform(b,st,a,z,{from:-125,to:135,paving:0x77706b,green:true,
      axis:d=>(besideRoad(c,st,d,n)+besideRoad(c,st,d,n+1))/2,
      half:d=>Math.abs(besideRoad(c,st,d,n+1)-besideRoad(c,st,d,n))/2-rim})
    if(!plan)continue
    // Ballast between the roads, where the plain between two banks would show.
    const [head,tail]=[plan.roads[0][0]-30,plan.roads.at(-1)![0]+60].map(t=>st.d+c.dir*t)
    const s=Math.max(a,Math.min(head,tail)),e=Math.min(z,Math.max(head,tail)),half=plan.gap/2-1.5
    if(e-s>.05)b.sweep('stone',s,e,[[-half,-.6],[half,-.6]],0xa8a29a,2.2,4,d=>gapAt(c,d)/2,undefined,false,d=>(gapAt(c,d)/2-1.5)/half)
    if(st.stop.code==='P155')for(const n of [1,3])lowPlatform(b,st,a,z,{from,to,hall:[-161,-57],paving:0x8f8d88,green:false,
      axis:d=>(wideRoad(c,st,d,n)+wideRoad(c,st,d,n+1))/2,
      half:d=>Math.abs(wideRoad(c,st,d,n+1)-wideRoad(c,st,d,n))/2-rim})
  }
}
const reach=(b:Batch,st:Platform,a:number,z:number,p:number,q:number):[number,number]=>{
  const u=st.d+b.course.dir*p,v=st.d+b.course.dir*q
  return [Math.max(a,Math.min(u,v)),Math.min(z,Math.max(u,v))]
}
const roofless:Record<string,[number,number]>={P160:[-126.9,-46.2],P163:[-104.8,-26],P166:[-18.5,59.3]}
function fourYard(b:Batch,st:Platform,plan:Four,a:number,z:number){
  const c=b.course,[p,q]=reach(b,st,a,z,-128,128)
  if(q-p<.05)return
  const gap=gapAt(c,st.d),[own,far]=c.dir===1?plan.loops:[plan.loops[1],plan.loops[0]]
  b.sweep('stone',p,q,[[-own-2.6,-.6],[gap+far+2.6,-.6]],0xa8a29a,2.2,4)
  for(const x of [plan.near/2,gap-plan.near/2])
    lowPlatform(b,st,a,z,{from:-122,to:122,hall:roofless[st.stop.code],paving:plan.paving,green:true,wrap:st.stop.code==='P165',axis:()=>x,half:()=>plan.near/2-rim})
}
function shrubBed(b:Batch,st:Platform,a:number,z:number){
  const c=b.course,[p,q]=reach(b,st,a,z,garden.from,garden.to)
  if(q-p<.05)return
  const axis=(d:number)=>gapAt(c,d)/2,half=(d:number)=>gapAt(c,d)/2-sidingAt(c,d)-rim
  b.sweep('cement',p,q,[[-1,-.6],[-1,.5],[-.93,.5]],0x6f6a63,1,4,axis,undefined,false,half)
  b.sweep('cement',p,q,[[.93,.5],[1,.5],[1,-.6]],0x6f6a63,1,4,axis,undefined,false,half)
  b.sweep('stone',p,q,[[-.93,.49],[-.4,.56],[.4,.56],[.93,.49]],0x908b80,1.6,4,axis,undefined,false,half)
  if(!b.kit.has('Seoul foliage'))return
  const n=Math.floor((garden.to-garden.from)/6.5)
  for(let i=0;i<n;i++){
    const rng=random(30119+i*977),t=garden.from+(i+.3+rng()*.5)*6.5,d=st.d+c.dir*t
    if(d<p||d>=q)continue
    const v=b.coord(d,axis(d)+c.dir*(rng()*4.4-2.2),.5)
    // Clipped mounds (#797): a few low crowns grown into one.
    const wide=.8+rng()*.5
    for(const [p,q] of [[0,0],[1,.3],[-1,-.25],[.2,.8]])tree(b,v.x+p*wide*.75,v.y,v.z+q*wide*.75,1.5+rng()*.35,rng,wide*1.7,true)
  }
}
function lowPlatform(b:Batch,st:Platform,a:number,z:number,low:Low){
  const c=b.course,{axis,half,green}=low,[p,q]=reach(b,st,a,z,low.from,low.to)
  if(q-p<.05)return
  const hall=low.hall?reach(b,st,a,z,...low.hall):[p,p] as [number,number],steps=4
  b.sweep('cement',p,q,[[-1,-.6],[-1,height-.1],[1,height-.1],[1,-.6]],0x9a958b,.5,steps,axis,undefined,false,half)
  b.sweep('paving-open',p,q,[[-4.4,height-.1],[-4.4,height],[4.4,height],[4.4,height-.1]],low.paving,2.1,steps,axis,undefined,false,d=>half(d)/4.4)
  for(const side of [-1,1]){
    const edge=(d:number)=>axis(d)+side*half(d)
    b.sweep('paint',p,q,[[-side*.02-.06,height+.012],[-side*.02+.06,height+.012]],0xe2ded2,1,steps,edge)
    b.sweep('bumps',p,q,[[-side*.95-.15,height+.014],[-side*.95+.15,height+.014]],0xffffff,.6,steps,edge)
  }
  // Suwon: a pitched roof on square posts, white over a cyan foot as on the
  // Line 1 island beside it. The others have green wings on green posts
  // (#20279, #24564). The hall covers the rest.
  const [mid,rim]=green?[4.3,4.72]:[4.92,4.32],beam=green?0x4d8a62:0x9aa4a6
  for(const [u,v] of clip([p,q],hall)){
    const w=(d:number)=>half(d)-.25
    const sheet=(h:number,k=1):ProfilePoint[]=>[[-1,rim+h,k],[0,mid+h,k],[1,rim+h,k]]
    b.sweep('roof-deck',u,v,sheet(0,2.2),green?0x77705f:0x8d9190,.8,steps,axis,undefined,false,w)
    b.sweep('base',u,v,sheet(.09),green?0x557f67:0x87a5b3,1,steps,axis,undefined,false,w)
    for(const side of [-1,1]){
      const edge=(d:number)=>axis(d)+side*w(d),tube=(d:number)=>axis(d)+side*w(d)*.6
      b.sweep('paint',u,v,[[-.03,rim-.14],[-.03,rim+.18],[.03,rim+.18],[.03,rim-.14]],green?0x5d9a70:0x6f8f9f,1,steps,edge)
      const y=green?mid+(rim-mid)*.6-.12:4.38
      b.sweep('lamp',u,v,[[-.05,y+.04],[-.05,y],[.05,y],[.05,y+.04]],0xdce8f9,1,steps,tube)
    }
  }
  const lo=st.d+c.dir*low.from,pitch=9.6
  for(let i=0;i<=Math.floor((low.to-low.from-3)/pitch);i++){
    const d=lo+c.dir*(1.5+i*pitch)
    if(d<p||d>=q)continue
    const under=d>=hall[0]&&d<hall[1],x=axis(d),top=under?6.2:green?4.3:4.8
    if(green){
      b.box('paint',d,x,(top+height)/2,.3,top-height,.3,under?0xcfcabd:0x5d9378)
      b.box('rubber',d,x,height+.07,.34,.14,.34,0x2b2d2e)
      // Yellow warning wraps at Pyeongtaek (#28842), without their lettering.
      if(low.wrap&&i%2===0)b.box('paint',d,x,height+1.3,.35,1.9,.35,0xd99b27)
    }else{
      b.box('base',d,x,(top+height)/2,.52,top-height,.52,0xdfe0dc)
      b.box('paint',d,x,height+.55,.54,1.1,.54,0x4fb5c0)
      b.box('rubber',d,x,height+.07,.56,.14,.56,0x2b2d2e)
    }
    if(under)b.box('lamp',d,x+1.2,5,.15,.05,1.3,0xdce8f9)
    else if(green)for(const s of [-1,1])b.rod('paint',b.coord(d,x,mid-.12),b.coord(d,x+s*(half(d)-.35),rim-.1),.06,beam,.18)
    else b.box('paint',d,x,4.3,half(d)*2-.6,.16,.14,beam)
    // Tall white louvred cabinet beside a post (#24564).
    if(low.wrap&&i%8===3){
      const o=d-c.dir*.72
      b.box('base',o,x,height+1.02,.86,1.9,.8,0xdcd9cf)
      for(const s of [-1,1])for(let j=0;j<9;j++)b.box('base',o+s*.405,x,height+.3+j*.18,.66,.05,.012,0x9b9a92)
      for(const s of [-1,1])b.box('steel',o,x+s*.3,height+.04,.08,.08,.7,0x6d7072)
    }
    if(i%3===1){
      b.box('base',d+c.dir*3,x,height+.43,.45,.07,1.8,0x995e32)
      b.box('steel',d+c.dir*3,x,height+.2,.3,.4,1.5,0x3f4344)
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
