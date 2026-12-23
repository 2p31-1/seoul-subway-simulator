import type {Course} from '../course.ts'
import {groves,lineside,sheds,type Finish,type House} from '../seoul/line1-lineside.ts'
import type {NoiseRun} from '../seoul/noise.ts'
import {type Batch,random} from './geometry.ts'
import {finishPitch} from './platform-finish.ts'
import {tree} from './seoul-facades.ts'
import {barrier,vergeLand} from './verge.ts'

// Mapped and filmed walls which stand clear of the tracks, often beyond
// the sidings. Their lines are fixed in the world, so both directions and
// every service of Line 1 see the same wall.
const styles:Record<Finish,NoiseRun['style']>={
  block:'blockWall',retaining:'blockWall',low:'low',tall:'upright',panel:'greenPanel',
  grey:'grey',pastel:'pastel',foldedPale:'foldedPale',greenMesh:'greenMesh',greenPane:'greenPane'
}
// Chainage, distance to the right and level above the rail.
type Pin=[d:number,x:number,rise:number]
export type Wall={style:NoiseRun['style'],shrubs:number,bank:number,seed:number,pins:Pin[]}
const cache=new WeakMap<Course,{land:unknown,walls:Wall[]}>()

function locate(c:Course,coarse:number[][],x:number,z:number){
  let best=Infinity,d=0
  for(const [s,u,v] of coarse){
    const q=(x-u)**2+(z-v)**2
    if(q<best){best=q;d=s}
  }
  if(best>90**2)return
  let f=c.frame(d)
  for(let i=0;i<4;i++){
    d=Math.max(0,Math.min(c.length,d+(x-f.x)*f.dx+(z-f.z)*f.dz))
    f=c.frame(d)
  }
  const right=(z-f.z)*f.dx-(x-f.x)*f.dz
  if(Math.abs(right)>75||Math.abs((x-f.x)*f.dx+(z-f.z)*f.dz)>1)return
  return {d,x:right,y:f.y}
}

export function linesideWalls(c:Course):Wall[]{
  if(!/^K1[SDG]?$/.test(c.line.code))return []
  const land=vergeLand.get(c),saved=cache.get(c)
  if(saved&&saved.land===land)return saved.walls
  const coarse:number[][]=[],walls:Wall[]=[]
  for(let d=0;d<=c.length;d+=40){
    const f=c.frame(d)
    coarse.push([d,f.x,f.z])
  }
  for(const [seed,[,finish,shrubs,xz,bank=0]] of lineside.entries()){
    let pins:Pin[]=[]
    const flush=()=>{
      if(pins.length>1){
        if(pins[0][0]>pins[pins.length-1][0])pins.reverse()
        // Drop the few pins which double back on a tight bend.
        const ahead=pins.filter(([d],i)=>!i||d>Math.max(...pins.slice(0,i).map(p=>p[0]))+.5)
        if(ahead.length>1&&ahead[ahead.length-1][0]-ahead[0][0]>12)
          walls.push({style:styles[finish],shrubs,bank,seed,pins:ahead})
      }
      pins=[]
    }
    for(let i=2;i<xz.length;i+=2){
      const [a,b,u,v]=xz.slice(i-2,i+2),n=Math.max(1,Math.ceil(Math.hypot(u-a,v-b)/9))
      for(let j=i>2?1:0;j<=n;j++){
        const x=a+(u-a)*j/n,z=b+(v-b)*j/n,p=locate(c,coarse,x,z)
        // Streets pass through the line of the wall.
        if(!p||c.tunnel(p.d)||land?.water?.(x,z)||land?.railPierClear?.(x,z,.25)===false){flush();continue}
        // They stand on the formation, or higher where the ground does. The
        // footing reaches down the bank.
        const rise=land?.ground?land.ground(x,z)-p.y:-.6
        pins.push([p.d,p.x,bank||Math.max(-.6,Math.min(2.4,rise))])
      }
    }
    flush()
  }
  cache.set(c,{land,walls})
  return walls
}

function along(pins:Pin[],k:1|2){
  return (d:number)=>{
    let i=1
    while(i<pins.length-1&&pins[i][0]<d)i++
    const [p,q]=[pins[i-1],pins[i]],t=Math.max(0,Math.min(1,(d-p[0])/(q[0]-p[0])))
    return p[k]+(q[k]-p[k])*t
  }
}

// Section of the bank: distance out from the wall and level above the rail.
const foot=(bank:number)=>{
  const reach=Math.min(2.4,bank*.8)
  return [[.12,bank+.1],[reach*.45,bank*.62],[reach,-.6]]
}
function bankAt(bank:number,out:number){
  const [p,q,r]=foot(bank),[u,v]=out<q[0]?[p,q]:[q,r]
  return u[1]+(v[1]-u[1])*Math.min(1,(out-u[0])/(v[0]-u[0]))
}

type Stand={d:number;x:number;z:number;height:number;seed:number}
const stands=new WeakMap<Course,Stand[]>()
/** Trees of the rows, counted along the row so that both directions agree. */
function lineTrees(c:Course){
  let list=stands.get(c)
  if(list)return list
  stands.set(c,list=[])
  if(!/^K1[SDG]?$/.test(c.line.code))return list
  const coarse:number[][]=[]
  for(let d=0;d<=c.length;d+=40){
    const f=c.frame(d)
    coarse.push([d,f.x,f.z])
  }
  for(const [n,[,height,gap,xz]] of groves.entries()){
    const rng=random(n*6151+11)
    let rest=gap*rng()
    for(let i=2;i<xz.length;i+=2){
      const [a,b,u,v]=xz.slice(i-2,i+2),length=Math.hypot(u-a,v-b)
      for(;rest<length;rest+=gap*(.6+rng()*.8)){
        const t=rest/length,out=(rng()-.5)*Math.min(3,gap),x=a+(u-a)*t+(v-b)/length*out,z=b+(v-b)*t-(u-a)/length*out
        const seed=Math.floor(rng()*1e9),tall=height*(.72+rng()*.5),p=locate(c,coarse,x,z)
        if(p&&!c.tunnel(p.d))list.push({d:p.d,x,z,height:tall,seed})
      }
      rest-=length
    }
  }
  return list
}

const rows=new WeakMap<Course,{a:number;z:number;p:number;q:number;top:number;depth:number;house?:House}[]>()
function lineSheds(c:Course){
  let list=rows.get(c)
  if(list)return list
  rows.set(c,list=[])
  if(!/^K1[SDG]?$/.test(c.line.code))return list
  const coarse:number[][]=[]
  for(let d=0;d<=c.length;d+=40){
    const f=c.frame(d)
    coarse.push([d,f.x,f.z])
  }
  for(const [,top,depth,[x,z,u,v],house] of sheds){
    const ends=[locate(c,coarse,x,z),locate(c,coarse,u,v)]
    const [p,q]=ends
    if(!p||!q||c.tunnel(p.d)||p.x*q.x<=0)continue
    const [n,f]=p.d<q.d?[p,q]:[q,p]
    list.push({a:n.d,z:f.d,p:n.x,q:f.x,top,depth,house})
  }
  return list
}

export function line1Lineside(b:Batch,a:number,z:number){
  const c=b.course,land=vergeLand.get(c)
  for(const h of lineSheds(c)){
    const from=Math.max(a,h.a),to=Math.min(z,h.z)
    if(from>=to)continue
    const s=Math.sign(h.p),x=(d:number)=>h.p+(h.q-h.p)*(d-h.a)/(h.z-h.a)
    const strip=(low:number,high:number,out:number,color:number,key='base')=>
      b.sweep(key,from,to,[[-s*out,low],[-s*out,high]],color,2.4,8,x)
    const outline:[number,number][]=[[0,-5],[0,h.top],[s*h.depth,h.top],[s*h.depth,-5]]
    if(h.house){
      const {floors,wall,band}=h.house,storey=(h.top-.5)/floors
      b.sweep('wall-brick',from,to,outline,wall,finishPitch['wall-brick'],8,x)
      strip(h.top-.3,h.top,.12,band)
      for(let i=0;i<floors;i++){
        const y=i*storey+.95
        strip(y,y+1.35,.03,0x55676b,'steel')
        strip(y+1.35,y+1.6,.09,band)
        strip(y-.14,y,.09,band)
      }
      // Brickwork between the windows, counted from one end.
      const n=Math.max(2,Math.round((h.z-h.a)/3)),bay=(h.z-h.a)/n
      for(let i=0;i<=n;i++){
        const d=h.a+i*bay
        if(d>=from&&d<=to)b.box('wall-brick',d,x(d)-s*.03,h.top/2,.12,h.top-.3,i%n?.55:.9,wall)
      }
      for(const d of [h.a,h.z])if(d>=from&&d<=to)
        b.box('wall-brick',d,x(d)+s*h.depth/2,(h.top-5)/2,h.depth,h.top+5,.12,wall)
      continue
    }
    b.sweep('base',from,to,outline,0xdcdcd6,2.4,8,x)
    b.sweep('base',from,to,[[-s*.35,h.top+.12],[s*(h.depth+.35),h.top+.12]],0x7f9b90,2.4,8,x)
    strip(h.top-.35,h.top+.12,.35,0x6d8a80)
    strip(h.top-1.35,h.top-.6,.03,0x8d5248)
    strip(h.top-2.5,h.top-2.05,.03,0x8d5248)
    strip(h.top-3.9,h.top-2.8,.03,0x66787f,'steel')
    for(let i=0;h.a+2+i*3.2<h.z;i++){
      const d=h.a+2+i*3.2
      if(d>=from&&d<to)b.box('base',d,x(d)-s*.05,h.top-3.35,.1,1.14,i%3?.1:.75,0xdcdcd6)
    }
    for(const d of [h.a,h.z])if(d>=from&&d<=to)
      b.box('base',d,x(d)+s*h.depth/2,(h.top-5)/2,h.depth,h.top+5,.12,0xd3d3cd)
  }
  if(land?.ground&&b.kit.has('Seoul foliage'))for(const t of lineTrees(c)){
    if(t.d<a||t.d>=z)continue
    const low=t.height<4.3,rng=random(t.seed),width=t.height*(low?1.05:.72)
    if(land.plantingClear(t.x,t.z,low?.8:width*.4))tree(b,t.x,land.ground(t.x,t.z)-.12,t.z,t.height,rng,width,low)
  }
  for(const wall of linesideWalls(c)){
    const {pins,style,shrubs,bank}=wall,first=pins[0][0],last=pins[pins.length-1][0]
    if(first>=z||last<=a)continue
    const x=along(pins,1),lift=along(pins,2),side=x((first+last)/2)<0?-1:1
    barrier(b,{first,last,side,style,a:Math.max(a,first),z:Math.min(z,last)},side,x,{x,lift})
    // Earth runs from the foot of the wall down to the formation.
    if(bank){
      const slope=foot(bank).map(([u,y])=>[-side*u,y] as [number,number])
      b.sweep('stone',Math.max(a,first),Math.min(z,last),side>0?slope.reverse():slope,0x7b7c69,2.4,2,x)
    }
    if(!shrubs||!b.kit.has('Seoul foliage'))continue
    // Slots are counted from the same end in both directions.
    const hedge=bank>0&&shrubs>1,pitch=hedge?.8:shrubs>1?1.7:4.3,origin=c.dir>0?first:last
    for(let i=0;i*pitch<last-first;i++){
      const rng=random(Math.imul(wall.seed+1,7919)+i*104729),d=origin+c.dir*(i+rng()*.8)*pitch
      if(d<a||d>=z||d<first||d>last||rng()<(shrubs>1?.08:.3))continue
      const width=(hedge?2.3:1.7)+rng()*1.1,out=hedge?.35+rng()*1.7:bank?.7+rng()*1.3:1.35+rng()*.5
      const p=b.coord(d,x(d)-side*out,bank?bankAt(bank,out)-.1:lift(d)-.1)
      if(land&&!land.plantingClear(p.x,p.z,width))continue
      tree(b,p.x,p.y,p.z,(hedge?2:shrubs>1?1.7:1.1)+rng()*1.1,rng,width,true)
    }
  }
}
