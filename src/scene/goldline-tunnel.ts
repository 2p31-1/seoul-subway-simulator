import {AdditiveBlending,ExtrudeGeometry,MeshBasicMaterial,Shape} from 'three'
import type {Course} from '../course.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {seoulTunnel,tunnelProfile} from './seoul-tunnel.ts'
import {junction,railCentre} from './turnout.ts'
import {gapAt,proportions} from './way.ts'

// Gimpo Goldline. The rear-cab ride ptJN14apaVc shows one twin-track vault
// all the way from Gurae to Gimpo Airport, opening into a box with piers just
// before each station, and a plain box between Yangchon and Gurae. A raised
// walkway with a baluster railing runs between the roads. Heights, spacings
// and the lengths of the boxes are read off the frames and are estimates.
const {PI}=Math
const spring=2.35,rise=3.3
// Boxes reach this far from a station centre. Gurae has a longer one on the
// Yangchon side and another over its turnouts on the Masan side.
const reach=52,gurae={before:240,after:165}
const deck=.83,halfDeck=.3,rail=1.2
// The walkway stops for the crossovers, as fractions between two stations.
const breaks:[from:string,to:string,start:number,end:number][]=[['G106','G107',.765,.805],['G108','G109',.945,.985]]
// The wall lamps light the whole lining evenly. The scene has only a few real
// lights, so their spill is a thin additive skin just inside the concrete.
const spill='goldline-spill'
const cutsOf=new WeakMap<Course,number[]>()
const gapsOf=new WeakMap<Course,[number,number][]>()

export const goldlineSlab=(c:Course)=>c.line.code==='Km'
const boxed=(c:Course,s:Course['stations'][number],side:number)=>
  s.stop.code!=='G101'?reach:side*c.dir>0?gurae.after:gurae.before
function crossovers(c:Course){
  let list=gapsOf.get(c)
  if(!list)gapsOf.set(c,list=breaks.flatMap(([from,to,start,end])=>{
    const [p,q]=[from,to].map(code=>c.stations.find(s=>s.stop.code===code)?.d)
    if(p===undefined||q===undefined)return []
    return [[start,end].map(u=>p+(q-p)*u).sort((x,y)=>x-y) as [number,number]]
  }))
  return list
}
export const goldlineWalk=(c:Course,d:number)=>!crossovers(c).some(([p,q])=>d>p&&d<q)
/** Distances at which the lining changes between vault and box. */
export function goldlineCuts(c:Course){
  if(c.line.code!=='Km')return []
  let cuts=cutsOf.get(c)
  if(!cuts)cutsOf.set(c,cuts=c.stations.filter(s=>s.stop.code!=='G100')
    .flatMap(s=>[s.d-boxed(c,s,-1),s.d+boxed(c,s,1)]).filter(d=>d>0&&d<c.length))
  return cuts
}
/** Every place where a section has to start or end. */
export const goldlineSplits=(c:Course)=>c.line.code==='Km'?[...goldlineCuts(c),...crossovers(c).flat()]:[]
export function goldlineShape(c:Course,d:number):'vault'|'piers'|'box'{
  const st=c.nearest(d)
  if(st.stop.code!=='G100'&&Math.abs(d-st.d)<boxed(c,st,d-st.d))return 'piers'
  const [first,second]=['G100','G101'].map(code=>c.stations.find(s=>s.stop.code===code)?.d)
  if(first===undefined||second===undefined)return 'vault'
  return (d-second)*(first-second)>0?'box':'vault'
}
/** Which side of its track the power rail is on. It runs along the wall and
 * changes to the middle where a platform takes that place (frames 60488, 60492
 * and 60544). */
export function goldlinePower(c:Course,d:number,second:boolean){
  const st=c.nearest(d),platform=st.layout!=='island'&&(goldlineShape(c,d)==='piers'||Math.abs(d-st.d)<st.half+20)
  return second===platform?-1:1
}
export function goldlineVault(wall:number):ProfilePoint[]{
  const line:ProfilePoint[]=[[-wall,-.4,.55]]
  for(let i=0;i<=24;i++){
    const t=PI*i/24
    line.push([-wall*Math.cos(t),spring+rise*Math.sin(t),.94+.06*Math.cos(t*4)])
  }
  line.push([wall,-.4,.55])
  return line
}

/** The link from the Gimpo Airport road to the Yangchon road, seen in frames
 * 60504 and 60626. It leaves the first on the Yangchon side of the break. */
export function goldlineLink(c:Course,p:number,q:number){
  const half=24,mid=(p+q)/2,start=mid-c.dir*half,end=mid+c.dir*half
  const main=(d:number)=>c.dir>0?0:gapAt(c,d),other=(d:number)=>gapAt(c,d)-main(d)
  const axis=(d:number)=>{
    const t=Math.min(1,Math.max(0,(d-start)/(end-start)))
    return main(d)+(other(d)-main(d))*t*t*(3-2*t)
  }
  return {start,end,main,other,axis,low:mid-half,high:mid+half}
}
/** Rails, blades and bearers of a road that joins `main` to `other`. A stub
 * has blades at its start only. */
export function drawLink(b:Batch,a:number,z:number,{start,end,main,other,axis,low,high}:ReturnType<typeof goldlineLink>,stub=false){
  const w=railCentre(b.course.line.train.gauge)
  if(start>=a&&start<z)junction(b,start,end,main,axis)
  if(!stub&&end>=a&&end<z)junction(b,end,start,other,axis)
  // The blades take over where the heads would run into the main rails.
  const from=Math.max(a,low+4),to=Math.min(z,high-4)
  if(to>from)for(const x of [-w,w]){
    b.sweep('steel',from,to,[[x-.061,-.157],[x-.031,-.09],[x-.031,-.02],[x+.031,-.02],[x+.031,-.09],[x+.061,-.157]],0x86563b,1,1,axis,undefined,true)
    b.sweep('chrome',from,to,[[x-.034,-.02],[x-.033,-.002],[x+.033,-.002],[x+.034,-.02]],0xb5aca0,1,1,axis,undefined,true)
  }
  // Timber bearers lie across the slab under the whole link.
  for(let d=Math.ceil(Math.max(a,low)/.625)*.625;d<Math.min(z,high);d+=.625){
    const x=axis(d),near=Math.abs(x-main(d))<Math.abs(x-other(d))?main(d):other(d)
    b.box('sleeper',d,(x+near)/2,-.263,Math.abs(x-near)+2.4,.23,.24,0x6d5a49)
  }
}

function repeat(a:number,z:number,pitch:number,draw:(d:number,i:number)=>void,offset=0){
  for(let i=Math.ceil((a-offset)/pitch);i*pitch+offset<z-1e-5;i++)draw(i*pitch+offset,i)
}

/** Material of the thin skin that carries the spill of the wall lamps. */
export function spillSkin(b:Batch){
  if(!b.kit.has(spill))b.kit.set(spill,new MeshBasicMaterial({map:b.kit.material('liner').map,
    transparent:true,depthWrite:false,blending:AdditiveBlending}))
  return spill
}

let collar:ExtrudeGeometry|undefined
/** The end wall that closes the corners between a box and the vault. */
export function goldlinePortal(b:Batch,d:number){
  const c=b.course,centre=gapAt(c,d)/2,{side,roof}=proportions(c),span=centre+side
  // Drawn at the scale of the box, so only the width is stretched.
  if(!collar){
    const face=new Shape(),top=roof+.12
    face.moveTo(-1,spring)
    for(let i=1;i<=32;i++){const t=PI*i/32;face.lineTo(-Math.cos(t),spring+rise*Math.sin(t))}
    face.lineTo(1,top);face.lineTo(-1,top);face.closePath()
    collar=new ExtrudeGeometry(face,{depth:.3,bevelEnabled:false}).translate(0,0,-.15)
  }
  b.place(collar,'cement',d,centre,0,span,1,1,0x9a9b93)
}

export function goldlineTunnel(b:Batch,a:number,z:number){
  const c=b.course,shape=goldlineShape(c,(a+z)/2)
  if(shape==='piers')return seoulTunnel(b,a,z,false)
  const {side,roof}=proportions(c)
  const centre=(d:number)=>gapAt(c,d)/2,half=(d:number)=>side+centre(d),width=(d:number)=>half(d)/side
  // Frames 60626 and 9092 show the lamps 7 to 8 m apart, 60404 rather more.
  const pitch=9
  const light=(d:number,_x:number,y:number)=>{
    const pool=.5+.5*Math.cos(2*PI*(d-1.25)/pitch)
    return (.78+.42*pool*pool)*(.7+.3*Math.min(1,Math.max(0,y)/1.5))
  }
  const glow=(d:number,_x:number,y:number)=>{
    const pool=.5+.5*Math.cos(2*PI*(d-1.25)/pitch)
    return (.42+.5*pool*pool)*(.45+.55*Math.min(1,Math.max(0,y)/2.4))
  }
  const vault=shape==='vault'
  b.sweep('liner',a,z,vault?goldlineVault(side):tunnelProfile('box',side,roof),0xaec4b9,4.8,1.5,centre,light,false,width)
  const skin=.985
  const inner=(vault?goldlineVault(side):tunnelProfile('box',side,roof)).map(([x,y]):ProfilePoint=>[x*skin,y>spring?spring+(y-spring)*skin:y])
  b.sweep(spillSkin(b),a,z,inner,0xcfe3d6,4.8,3.5,centre,glow,false,width)
  b.sweep('bed',a,z,[[-side,-.38],[side,-.38]],0x4c4d4d,3,1.5,centre,undefined,false,width)
  // Lining joints of the travelling formwork.
  if(vault)repeat(a,z,10,d=>{
    const line=goldlineVault(side),w=width(d),m=centre(d)
    for(let i=1;i<line.length;i+=2){
      const p=line[i-1],q=line[Math.min(i+1,line.length-1)]
      b.rod('rubber',b.coord(d,m+p[0]*w,p[1]),b.coord(d,m+q[0]*w,q[1]),.014,0x5b5c57)
    }
  })
  // Raised walkway between the roads, low enough to step onto from a car.
  if(goldlineWalk(c,(a+z)/2)){
    b.sweep('cement',a,z,[[-halfDeck,deck-.13,.6],[-halfDeck,deck],[halfDeck,deck],[halfDeck,deck-.13,.6],[-halfDeck,deck-.13,.4]],0x8f918c,2,1.5,centre,light)
    for(const s of [-1,1])b.sweep('steel',a,z,[[s*halfDeck-.02,deck-.1],[s*halfDeck-.02,deck+.025],[s*halfDeck+.02,deck+.025],[s*halfDeck+.02,deck-.1]],0xa9acab,1,3,centre)
    repeat(a,z,2,d=>{for(const s of [-1,1])b.box('steel',d,centre(d)+s*(halfDeck-.05),(deck-.51)/2,.07,deck+.25,.07,0xa09f9b)})
    b.sweep('steel',a,z,[[-.035,deck+rail-.05],[-.035,deck+rail],[.035,deck+rail],[.035,deck+rail-.05],[-.035,deck+rail-.05]],0xb4b6b3,1,3,centre)
    repeat(a,z,.8,d=>b.box('steel',d,centre(d),deck+rail/2,.05,rail,.07,0xb4b6b3))
  }
  for(const [p,q] of crossovers(c))drawLink(b,a,z,goldlineLink(c,p,q))
  for(const s of [-1,1]){
    const edge=(d:number)=>centre(d)+s*half(d),x=-s
    b.sweep('cement',a,z,[[0,.12],[x*.62,.12],[x*.62,-.4]],0x83847f,3,2,edge,light)
    // Two cable trays on the wall, and the supply cable up on the vault.
    for(const y of [1.33,2.55]){
      b.sweep('steel',a,z,[[0,y-.07],[x*.17,y-.07],[x*.17,y+.05]],0xbcc0bb,1,2,edge,light)
      for(const q of [.05,.11])b.sweep('rubber',a,z,[[x*(q-.022),y-.06],[x*q,y-.018],[x*(q+.022),y-.06]],0x2d2f30,1,5,edge)
    }
    const u=vault?.8:1,high=vault?spring+rise*Math.sqrt(1-u*u)-.05:4.3
    const conduit=(d:number)=>centre(d)+s*(half(d)*u-.03)
    b.sweep('rubber',a,z,[[-.03,high],[0,high-.035],[.03,high],[0,high+.035],[-.03,high]],0x3a3c3b,1,5,conduit)
    repeat(a,z,4,d=>{for(const y of [1.33,2.55])b.box('steel',d,edge(d)+x*.085,y-.1,.17,.045,.05,0x8b8e8a)})
    const v=vault?.88:1,lamp=vault?spring+rise*Math.sqrt(1-v*v)-.04:3.7
    repeat(a,z,pitch,d=>{
      const q=centre(d)+s*(half(d)*v-.09)
      b.pole('steel',d,q+s*.05,lamp+.09,.1,.05,0x777a78)
      b.pole('lamp',d,q,lamp,.14,.2,0xf2fbf4)
    },1.25)
    // Lit guide panels low on the wall.
    repeat(a,z,56,d=>{
      b.box('steel',d,edge(d)+x*.03,.92,.06,.42,.36,0x808381)
      b.box('lamp',d,edge(d)+x*.066,.92,.012,.36,.3,0xe6f3ff)
    },s>0?20:48)
  }
  return true
}
