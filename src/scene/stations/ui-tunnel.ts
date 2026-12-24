import {ExtrudeGeometry,Shape} from 'three'
import {smoothstep} from '../../lines.ts'
import type {Course} from '../../course.ts'
import {PI,type Batch,type ProfilePoint} from '../geometry.ts'
import {spillSkin} from '../goldline-tunnel.ts'
import {drawLink} from '../tunnel-links.ts'
import {gapAt,proportions} from '../way.ts'

// Ui-Sinseol Line running tunnels, from a full cab ride listed in
// docs/seoul-station-survey.md. Two shield bores run from Sinseol-dong to a
// point just past the middle of Samyang–Hwagye. North of it, and around the
// stations and ventilation shafts, the line is a box with close wall piers.
// Fractions come from the running time between stations. Sizes are estimates
// against the 2.65 m wide cars.
const pairs:Record<number,{shafts?:number[],end?:number}>={
  114:{end:.55},115:{shafts:[.45]},116:{shafts:[.35]},117:{},118:{shafts:[.6]},119:{},120:{},121:{}
}
const throat=60,separation=7.2,shaft=14
// Halls without piers, in metres past the platform end. "south" is the end
// towards Sinseol-dong. A crossover fills each of the three long ones: it
// leaves the Bukhansan Ui road at its far end and meets the other road next to
// the platform (cab frames at 39, 1278 and 1383 s). Sinseol-dong opens into one
// vault over both roads, up to the bores. North of Solbat Park a short stub
// ends at a wall on the right (1329 to 1335 s).
type Hall={code:number,south:boolean,end:number,link?:[near:number,far:number],vault?:number,stub?:[toe:number,wall:number]}
const halls:Hall[]=[
  {code:122,south:false,end:90,link:[4,42],vault:12},
  {code:111,south:true,end:155,link:[112,150]},
  {code:111,south:false,end:22,stub:[4,36]},
  {code:110,south:true,end:42,link:[4,38]}
]
const recess=3.3,spring=2.4,rise=2.9
const number=(s:Course['stations'][number])=>Number(s.stop.code.slice(1))
type Room={a:number,z:number,at:(u:number)=>number,hall:Hall}
const roomsOf=new WeakMap<Course,Room[]>()
function rooms(c:Course){
  let out=roomsOf.get(c)
  if(out)return out
  out=[]
  const rising=number(c.stations.at(-1)!)>number(c.stations[0])
  if(c.line.code==='Kl')for(const hall of halls){
    const st=c.stations.find(s=>number(s)===hall.code)
    if(!st)continue
    const way=hall.south===rising?1:-1,at=(u:number)=>st.d+way*(st.half+u)
    const p=at(0),q=at(hall.end)
    out.push({a:Math.min(p,q),z:Math.max(p,q),at,hall})
  }
  roomsOf.set(c,out)
  return out
}
// The Bukhansan Ui road, and the side of it that faces the wall.
const upRoad=(c:Course)=>c.dir<0?()=>0:(d:number)=>gapAt(c,d)
const upWall=(c:Course)=>c.dir<0?-1:1
const between=(d:number,p:number,q:number)=>d>=Math.min(p,q)&&d<Math.max(p,q)
const vaulted=(c:Course,d:number)=>rooms(c).some(r=>r.hall.vault!==undefined&&between(d,r.at(r.hall.vault),r.at(r.hall.end)))
const recessed=(c:Course,d:number)=>rooms(c).some(r=>r.hall.stub&&between(d,r.at(0),r.at(r.hall.stub[1])))
/** Places where the lining changes, apart from the mouths of the bores. */
const steps=(c:Course)=>rooms(c).flatMap(r=>[r.hall.vault,r.hall.stub?.[1]].filter(u=>u!==undefined).map(r.at))

/** Turnouts, the stub and the walls that close the halls. */
export function uiPoints(b:Batch,a:number,z:number){
  const c=b.course
  if(c.line.code!=='Kl')return
  const up=upRoad(c),down=(d:number)=>gapAt(c,d)-up(d),wall=upWall(c),{roof,side}=proportions(c)
  for(const {at,hall} of rooms(c)){
    const ease=(d:number,start:number,end:number)=>smoothstep(0,1,Math.min(1,Math.max(0,(d-start)/(end-start))))
    if(hall.link){
      const [end,start]=hall.link.map(at)
      const axis=(d:number)=>up(d)+(down(d)-up(d))*ease(d,start,end)
      drawLink(b,a,z,{start,end,main:up,other:down,axis,low:Math.min(start,end),high:Math.max(start,end)})
    }
    if(hall.stub){
      const [start,stop]=hall.stub.map(at),way=Math.sign(stop-start),end=start+way*24
      const other=(d:number)=>up(d)+wall*recess,axis=(d:number)=>up(d)+wall*recess*ease(d,start,end)
      const tail=stop+way*1.5
      drawLink(b,a,z,{start,end,main:up,other,axis,low:Math.min(start,tail),high:Math.max(start,tail)},true)
      if(stop>=a&&stop<z){
        const x=other(stop)
        b.box('cement',stop+way*.15,x+wall*(side-recess/2),roof/2-.2,recess,roof+.4,.3,0x9b9992)
        for(const q of [-.72,.72])b.box('steel',stop-way*1.1,x+q,.2,.16,1.1,.2,0x55585a)
        b.box('steel',stop-way*1.25,x,.66,2.1,.3,.16,0xb4302a)
      }
    }
    if(hall.vault!==undefined){
      const d=at(hall.vault)
      if(d>=a&&d<z){
        const half=gapAt(c,d)/2+side
        const face=new Shape()
        face.moveTo(-half,roof);face.lineTo(half,roof);face.lineTo(half,spring+rise+.3);face.lineTo(-half,spring+rise+.3)
        face.closePath()
        b.place(new ExtrudeGeometry(face,{depth:.3,bevelEnabled:false}).translate(0,0,-.15),'cement',d,gapAt(c,d)/2,0,1,1,1,0x8d8b85)
      }
    }
  }
}
type Bore={from:number,to:number,bores:[number,number][]}
const plans=new WeakMap<Course,Bore[]>()
function plan(c:Course){
  let out=plans.get(c)
  if(out)return out
  out=[]
  if(c.line.code==='Kl')for(let i=1;i<c.stations.length;i++){
    const p=c.stations[i-1],q=c.stations[i],row=pairs[Math.min(number(p),number(q))]
    if(!row)continue
    // Fractions are measured from the southern station of the pair.
    const south=number(p)>number(q),vault=(s:typeof p)=>{
      const hall=halls.find(h=>h.vault!==undefined&&h.code===number(s))
      return s.half+(hall?hall.end-throat:0)
    }
    const from=p.d+vault(p),to=q.d-vault(q)
    const at=(t:number)=>south?p.d+(q.d-p.d)*t:q.d-(q.d-p.d)*t
    let a=from+throat,z=to-throat
    if(row.end!==undefined){
      if(south)z=Math.min(z,at(row.end))
      else a=Math.max(a,at(row.end))
    }
    if(z-a<40)continue
    const bores:[number,number][]=[]
    let start=a
    for(const d of (row.shafts??[]).map(at).sort((u,v)=>u-v)){
      bores.push([start,d-shaft])
      start=d+shaft
    }
    bores.push([start,z])
    out.push({from:a-throat,to:z+throat,bores})
  }
  plans.set(c,out)
  return out
}
export function uiBore(c:Course,d:number){
  return plan(c).some(p=>p.bores.some(([a,z])=>d>=a&&d<z))
}
/** Every mouth of a bore, with the direction that leads into it. */
export function uiMouths(c:Course){
  return plan(c).flatMap(p=>p.bores.flatMap(([a,z])=>[{d:a,into:1},{d:z,into:-1}]))
}
/** The tracks part before the bores, which need ground between them. */
export function uiSpacing(c:Course,d:number,base:number){
  const p=plan(c).find(v=>v.from<d&&d<v.to)
  if(!p)return base
  return base+(separation-base)*smoothstep(p.from,p.from+throat,d)*(1-smoothstep(p.to-throat,p.to,d))
}

/** Free half-width of a bore at a height above the rails. */
export const uiReach=(y:number,r=2.85,cy=2.1)=>Math.sqrt(Math.max(0,r*r-(y-cy)**2))
let ring:ExtrudeGeometry|undefined
export function uiMouth(b:Batch,d:number,into:number){
  const {tubeR,cy}=proportions(b.course),half=separation/2
  if(!ring){
    const q=Math.acos((cy+.45)/tubeR)
    const face=new Shape()
    face.moveTo(-half,-.45)
    face.absarc(0,cy,tubeR,-PI/2-q,-PI/2+q,true)
    face.lineTo(half,-.45)
    face.lineTo(half,5.6)
    face.lineTo(-half,5.6)
    face.closePath()
    ring=new ExtrudeGeometry(face,{depth:.5,curveSegments:24,bevelEnabled:false}).translate(0,0,-.25)
  }
  for(const x of [0,separation])b.place(ring,'cement',d,x,0,1,1,1,0x89897f)
  b.box('rubber',d+into*.5,separation,cy,tubeR*2,tubeR*2,.1,0x08090a)
  // Steps from the box floor up to the walkway.
  for(let i=0;i<4;i++)b.box('steel',d-into*(.42+.28*(3-i)),2.1,.02+.2*i,.62,.05,.28,0x8d9191)
}

function repeat(a:number,z:number,pitch:number,draw:(d:number)=>void,offset=0){
  for(let i=Math.ceil((a-offset)/pitch);i*pitch+offset<z-1e-5;i++)draw(i*pitch+offset)
}
export function uiTunnel(b:Batch,a:number,z:number,tube:boolean){
  const cuts=[a,...steps(b.course).filter(d=>d>a&&d<z).sort((p,q)=>p-q),z]
  for(let i=1;i<cuts.length;i++)stretch(b,cuts[i-1],cuts[i],tube)
  return true
}
function stretch(b:Batch,a:number,z:number,tube:boolean){
  const c=b.course,mid=(a+z)/2,vault=!tube&&vaulted(c,mid)
  // The wall steps back beside the stub.
  const back=!tube&&recessed(c,mid)?recess:0,wide=(s:number)=>s===upWall(c)?back:0
  const {roof,side,tubeR,cy}=proportions(c)
  const gap=(d:number)=>gapAt(c,d)
  const glow=(d:number,_x:number,y:number)=>{
    const pool=.5+.5*Math.cos(2*PI*(d-1.25)/12)
    return (1.05+1.5*pool*pool)*(.62+.38*Math.min(1,Math.max(0,y)/1.5))
  }
  // Lamps every 12 m on both walls light the lining all the way ahead.
  const shine=(d:number,_x:number,y:number)=>{
    const pool=.5+.5*Math.cos(2*PI*(d-1.25)/12)
    return (.08+.2*pool*pool)*(.4+.6*Math.min(1,Math.max(0,y)/2.4))
  }
  const skin=(line:ProfilePoint[],y0:number)=>line.map(([x,y]):ProfilePoint=>[x*.982,y>y0?y0+(y-y0)*.982:y])
  const bench=-1.86,shelf=1
  if(tube){
    const profile:ProfilePoint[]=[]
    for(let i=0;i<=24;i++){
      const t=PI*(1.32-1.64*i/24)
      profile.push([tubeR*Math.cos(t),cy+tubeR*Math.sin(t)])
    }
    b.sweep('liner',a,z,profile,0xb8b6b0,4.8,1.5,undefined,glow)
    b.sweep(spillSkin(b),a,z,skin(profile,cy),0xd8dcd8,4.8,3,undefined,shine)
    b.sweep('bed',a,z,[[-2,-.38],[2,-.38]],0x4a4a4c,3,1.5)
    // Segment rings catch the lamps all the way down the bore.
    const joint=profile.map(([x,y]):ProfilePoint=>[x*.995,cy+(y-cy)*.995])
    repeat(a,z-.04,1.5,d=>b.sweep('base',d,d+.035,joint,0x6f6f6c,1,1.5))
    // Walkway towards the other bore, with a galvanised railing.
    const edge=1.76,deck=.8
    b.sweep('cement',a,z,[[edge,-.4],[edge,deck],[Math.sqrt(tubeR**2-(deck-cy)**2),deck]],0x8f8e8a,3,1.5,undefined,glow)
    // Flat pale balusters under one handrail (cab frames at 174 and 318 s).
    b.sweep('steel',a,z,[[edge+.01,1.81],[edge+.01,1.86],[edge+.1,1.86],[edge+.1,1.81]],0xe4e6e5,1,1.5)
    repeat(a,z,1,d=>b.box('steel',d,edge+.055,(deck+1.82)/2,.09,1.82-deck,.03,0xe4e6e5),.5)
  }else{
    const middle=(d:number)=>gap(d)/2+upWall(c)*back/2,span=(d:number)=>(gap(d)/2+back/2+side)/side
    const box:ProfilePoint[]=[[-side,-.4,.55],[-side,1],[-side,roof-.55],[-side+.41,roof,.8],
      [side-.41,roof,.8],[side,roof-.55],[side,1],[side,-.4,.55]]
    const arch:ProfilePoint[]=[[-side,-.4,.55]]
    if(vault){
      for(let i=0;i<=20;i++)arch.push([-side*Math.cos(PI*i/20),spring+rise*Math.sin(PI*i/20)])
      arch.push([side,-.4,.55])
      b.sweep('liner',a,z,arch,0xb8b6b0,4.8,1.5,middle,glow,false,span)
    }else b.sweep('cement',a,z,box,0xb3b1ab,4.8,1.5,middle,glow,false,span)
    b.sweep(spillSkin(b),a,z,skin(vault?arch:box,1),0xd8dcd8,4.8,3,middle,shine,false,span)
    b.sweep('bed',a,z,[[-side,-.38],[side,-.38]],0x4a4a4c,3,1.5,middle,undefined,false,span)
    // Narrow piers stand close to both tracks. They part with the tracks.
    repeat(a,z,3,d=>{
      if(rooms(c).some(r=>d>=r.a&&d<r.z))return
      const m=gap(d)/2
      for(const x of m>2.35?[1.95,2*m-1.95]:[m])
        b.box('column',d,x,(roof-.38)/2,.3,roof+.38,.82,0xa5a39d)
    },1.5)
  }
  for(const s of tube?[-1]:[-1,1]){
    // Concrete bench with the power cables lying on it.
    const axis=(d:number)=>(s<0?0:gap(d))+s*wide(s)
    const wall=tube?Math.sqrt(tubeR**2-(shelf-cy)**2):side
    b.sweep('cement',a,z,[[s*wall,shelf],[-s*bench,shelf],[-s*bench,-.4]],0xa09f9a,3,1.5,axis,glow)
    for(const [q,y,r] of [[2.05,1.08,.07],[2.24,1.08,.07],[2.43,1.07,.055],[2.56,1.42,.03]] as const)
      b.sweep('rubber',a,z,[[s*q-r,y-r*.6],[s*q-r*.6,y+r],[s*q+r*.6,y+r],[s*q+r,y-r*.6]],0x2c2d2f,1,3,axis)
    repeat(a,z,24,d=>b.box('lamp',d,axis(d)+s*1.845,.62,.04,.24,.12,0xdfe9e2),7)
  }
  const y=tube?2.95:2.9
  repeat(a,z,12,d=>{
    for(const s of [-1,1]){
      const x=(s<0||tube?0:gap(d))+s*(wide(s)+(tube?Math.sqrt(tubeR**2-(y-cy)**2):side)-.12)
      b.box('steel',d,x,y,.14,.2,1.3,0x5a5c5e)
      b.box('lamp',d,x-s*.09,y,.06,.11,1.2,0xe6f0f5)
    }
  },1.25)
}
