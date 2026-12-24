// node scripts/seoul/audit-structures.mjs [K2 K3 K4 …]
// Capture the same sweep profiles, pier caps and suspended decks as the scene.
// This is an alignment regression check, not a civil engineering assessment.
import {pathToFileURL} from 'node:url'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {Batch} from '../../src/scene/geometry.ts'
import {spans} from '../../src/scene/bridges.ts'
import {seoulBridge} from '../../src/scene/seoul-bridges.ts'
import {viaduct} from '../../src/scene/way.ts'
import {sections} from '../../src/seoul/noise.ts'
import {barriers,openFence} from '../../src/scene/verge.ts'
import {platformEnd} from '../../src/scene/turnout.ts'
import {onHan} from '../../src/scene/han.ts'
import {guroLayout} from '../../src/scene/guro-yard.ts'
import {yeongjongBridge,yeongjongSpan} from '../../src/scene/yeongjong.ts'
import {magokBridge} from '../../src/scene/magok.ts'

const kit={has:k=>k!=='Seoul foliage',ownSign(){},material:name=>({name})}
const step=60 // World.advance
// Plinth height of every wall, 0.28 m under panels and 0.61 m under cast walls among them.
const plinths=new Set(Object.values(sections).filter(s=>!s.parapet).map(s=>s.foot))
const epsilon=.0001
const round=v=>Math.round(v*1000)/1000
const summary=()=>({sections:0,bridges:0,seams:0,deck:0,bank:0,screen:0,rail:0,bearings:0,ends:0,panels:0,beams:0})
const add=(result,kind,d,gap)=>{
  result.failed++
  if(result.issues.length<8)result.issues.push({kind,d:round(d),gap:round(gap)})
}
const report=()=>({counts:summary(),failed:0,issues:[]})

// Keep the real transforms, but do not build a mesh, load textures or require
// WebGL. In particular, box ends must be projected along the local tangent;
// comparing nominal chainages misses gaps on the outside of a curve.
class Probe extends Batch{
  profiles=[]
  boxes=[]
  beams=[]
  bridge=false
  constructor(c){super(c,kit)}
  add(_,key,matrix){
    // The Han River crossing uses longitudinal box girders under every
    // rail, oriented in world space rather than the current track frame.
    if(!this.bridge||key!=='paint'||!this.course.track.han)return
    const e=matrix.elements
    if(Math.abs(Math.hypot(e[0],e[1],e[2])-.49)>.001)return
    const end=sign=>[0,1,2].map(i=>e[12+i]+sign*.5*e[8+i])
    this.beams.push([end(-1),end(1)])
  }
  place(){}
  block(){}
  rod(){}
  pole(){}
  finish(){return this}
  box(key,d,x,y,w,h,l){
    if(this.bridge&&l>1&&w>.25)this.boxes.push({key,d,x,y,w,h,l})
  }
  sweep(key,a,z,p,color,tile,step,shift,lum,bank,stretch){
    const y=Math.min(...p.map(q=>q[1])),top=Math.max(...p.map(q=>q[1]))
    const lo=Math.min(...p.map(q=>q[0])),hi=Math.max(...p.map(q=>q[0]))
    let kind
    if(key==='cement'&&hi-lo>2&&y<-.5&&top<0)kind='deck'
    else if(key==='stone'&&y< -2)kind='bank'
    // Plinths of walls. Most end 0.28 m above the rails, cast ones at 0.61 m,
    // low kerbs and the feet of overgrown fences below the rails.
    else if(key==='cement'&&top>-.5&&top<.7&&hi-lo<.36&&y< -1)kind='screen'
    else if(key==='steel'&&top>.25&&hi-lo<.13)kind='rail'
    if(this.bridge||kind){
      const edge=d=>{
        const off=shift?shift(d):0,width=stretch?stretch(d):1
        return [lo*width+off,hi*width+off]
      }
      this.profiles.push({key,kind,a,z,y,top,from:edge(a),to:edge(z),parts:Math.ceil((z-a)/(step||3.2))})
    }
  }
}

function specialBridge(c,{a,b},probe,result){
  const {counts}=result
  if(c.track.han){
    const live=[]
    for(const [p,q] of probe.beams){
      const i=live.findIndex(o=>Math.hypot(o[0]-p[0],o[1]-p[1],o[2]-p[2])<.05)
      if(i<0)live.push(q)
      else {live[i]=q;counts.beams++}
    }
    // Six tracks, two independent continuous longitudinal beams each.
    if(live.length!==12)add(result,'Han-girder-chains',a,Math.abs(live.length-12))
  }else if(c.line.code==='Kc'){
    // The Girder at Ungilsan starts at the tunnel portal, not the
    // water-mask boundary. Inspect consecutive concrete deck segments.
    const pieces=probe.boxes.filter(p=>p.key==='cement'&&p.w>10&&p.h<1).sort((p,q)=>p.d-q.d)
    if(!pieces.length)add(result,'Ungilsan-deck',a,b-a)
    for(let i=1;i<pieces.length;i++){
      const p=pieces[i-1],q=pieces[i]
      const gap=q.d-p.d-(p.l+q.l)/2
      if(gap>.015)add(result,'Ungilsan-panel',q.d,gap)
      counts.panels++
    }
  }else{
    const deck=c.line.code==='K7'?'paint':c.frame((a+b)/2).x< -25000?'base':'cement'
    const members=probe.profiles.filter(p=>p.key===deck&&p.top<0&&
      (deck==='paint'?p.y< -1.9:p.to[1]-p.to[0]>2)&&p.a<=a+epsilon&&p.z>=b-epsilon)
    if(members.length<(deck==='base'?1:2))add(result,'missing-span',a,b-a)
    for(const member of members)counts.panels+=member.parts-1
  }
  return result
}

export function auditBridge(c,span,result=report(),draw=seoulBridge){
  const {a,b}=span
  result.counts.bridges++
  const code=c.line.code
  const probe=new Probe(c)
  probe.bridge=true
  if(code==='Ke'){
    const sea=yeongjongSpan(c)
    if(sea&&Math.abs(sea.a-a)<.01)yeongjongBridge(probe,a,b,sea)
    else magokBridge(probe,a,b)
  }else draw(probe,a,b)
  if(c.track.han||['K7','Ke','Kc'].includes(code))return specialBridge(c,span,probe,result)
  const {boxes,profiles}=probe
  for(const kind of ['girder','coping','road','parapet']){
    const use=({key,w,h})=>kind==='girder'?key==='paint'&&h>1.85&&w<.4:
      kind==='coping'?key==='steel'&&w>.4&&w<.6&&h<.2:
      kind==='road'?key==='base'&&w>4&&h>1:
      key==='cement'&&h<1&&w<.5
    const segments=boxes.filter(use)
    for(const side of [-1,1]){
      const pieces=segments.filter(o=>Math.sign(o.x)===side).sort((p,q)=>p.d-q.d)
      const continuous=profiles.filter(o=>Math.sign(o.from[0]+o.from[1])===side&&
        use({key:o.key,h:o.top-o.y,w:o.from[1]-o.from[0]})).sort((p,q)=>p.a-q.a)
      const road=code==='K3'||code==='K4'||code==='K2'&&c.frame(a).x>0
      if(!pieces.length&&!continuous.length&&(road||kind==='girder'||kind==='coping')){
        add(result,'missing-'+kind,a,b-a)
      }
      if(continuous.length){
        // Adjacent quads of a sweep share both endpoint indices. Only its
        // start, end and joins to other sweeps can have a longitudinal gap.
        let prior=a
        for(const p of continuous){
          result.counts.panels+=p.parts-1
          if(p.a-prior>.015)add(result,kind,p.a,p.a-prior)
          prior=Math.max(prior,p.z)
        }
        if(b-prior>.015)add(result,kind,b,b-prior)
      }
      const end=(p,s)=>{
        const f=c.frame(p.d),v=probe.coord(p.d,p.x,p.y)
        return {x:v.x+f.dx*p.l*.5*s,y:v.y,z:v.z+f.dz*p.l*.5*s}
      }
      for(let i=1;i<pieces.length;i++){
        const p=pieces[i-1],q=pieces[i],u=end(p,1),v=end(q,-1)
        const d=(p.d+q.d)/2,f=c.frame(d)
        const gap=(v.x-u.x)*f.dx+(v.z-u.z)*f.dz
        result.counts.panels++
        if(gap>.015)add(result,kind,d,gap)
      }
    }
  }
  // The road slabs flanking the rail deck have their own pier caps.
  const slabs=boxes.filter(o=>o.key==='base'&&o.w>4&&o.h>1).map(o=>({
    x:o.x,bottom:o.y-o.h/2,a:o.d-o.l/2,z:o.d+o.l/2}))
  for(const o of profiles)if(o.key==='base'&&o.to[1]-o.to[0]>4&&o.top-o.y>1)
    slabs.push({x:(o.from[0]+o.from[1])/2,bottom:o.y,a:o.a,z:o.z})
  for(const x of new Set(slabs.map(o=>o.x))){
    const road=slabs.filter(p=>p.x===x)
    const caps=boxes.filter(o=>o.key==='cement'&&Math.abs(o.x-x)<.05&&o.y< -1&&o.y> -3&&o.w>4)
    for(const d of [a,b]){
      result.counts.ends++
      const gap=Math.min(b-a,...caps.map(o=>Math.abs(o.d-d)-o.l*.5))
      if(gap>.03)add(result,'unsupported-end',d,gap)
    }
    for(const cap of caps){
      result.counts.bearings++
      let high=cap.y+cap.h/2
      const blocks=boxes.filter(o=>o!==cap&&Math.abs(o.d-cap.d)<=o.l*.5&&
        Math.abs(o.x-x)<cap.w*.5&&o.y<-.75&&o.y>cap.y).sort((p,q)=>p.y-q.y)
      for(const o of blocks)if(o.y-o.h/2<=high+.01)high=Math.max(high,o.y+o.h/2)
      const deck=road.find(p=>p.a<=cap.d+.01&&p.z>=cap.d-.01)
      if(!deck)add(result,'missing-road',cap.d,b-a)
      else if(deck.bottom-high>.01)add(result,'bearing',cap.d,deck.bottom-high)
    }
  }
  return result
}

function seam(result,d,left,right){
  result.counts.seams++
  for(const item of left){
    if(!item.kind||Math.abs(item.z-d)>epsilon)continue
    const next=right.filter(p=>p.kind===item.kind&&Math.abs(p.a-d)<epsilon&&
      Math.sign(p.from[0])===Math.sign(item.to[0])&&Math.abs(p.top-item.top)<.001)
    if(!next.length)continue // intentional change of profile, e.g. a portal
    const offset=Math.min(...next.map(p=>Math.max(item.to[0]-p.from[1],p.from[0]-item.to[1])))
    result.counts[item.kind]++
    if(!Number.isFinite(offset)||offset>.025)add(result,item.kind,d,offset)
  }
}

export function auditStructures(key,dir){
  const start=dir>0||key==='K2'?0:key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
  const {tracks,plan}=departure(db,key,start,dir)
  const c=new Course(plan.line,dir,tracks),result=report()
  const water=spans(c),sea=yeongjongSpan(c)
  for(const s of water)auditBridge(c,s,result)
  const cuts=new Set([0,c.length])
  for(let d=step;d<c.length;d+=step)cuts.add(d)
  for(const [d] of c.track.zones)cuts.add(d)
  for(const s of c.stations)for(const sign of [-1,1])cuts.add(platformEnd(c,s,sign))
  for(const {a,b} of water){cuts.add(a);cuts.add(b)}
  const sorted=[...cuts].filter(d=>d>=0&&d<=c.length).sort((a,b)=>a-b)
  let prev=[]
  const probe=new Probe(c)
  for(let i=1;i<sorted.length;i++){
    const a=sorted[i-1],z=sorted[i],mid=(a+z)/2
    if(z-a<.02)continue
    const station=c.nearest(mid)
    if(c.tunnel(mid)||onHan(c,mid)||guroLayout(c,mid)||sea&&sea.a<=mid&&mid<=sea.b||
       mid>=platformEnd(c,station,-1)&&mid<=platformEnd(c,station,1)){prev=[];continue}
    probe.profiles=[]
    probe.frames.clear()
    viaduct(probe,a,z)
    result.counts.sections++
    const current=probe.profiles
    if(prev.length&&current.length)seam(result,a,prev,current)
    if(current.some(o=>o.kind==='screen')){
      for(const run of barriers(c,a,z)){
        // The panes in a cutting stand on its retaining wall, without a plinth.
        if(openFence.test(run.style)||run.style==='cutting')continue
        const expected=run.side===0?2:1
        const walls=current.filter(o=>o.kind==='screen'&&o.a<=run.a+epsilon&&o.z>=run.z-epsilon)
        if(walls.length<expected)add(result,'short-wall',run.a,run.z-run.a)
      }
    }
    prev=current
  }
  return {key,dir,...result}
}

if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
  const keys=process.argv.length>2?process.argv.slice(2):Object.keys(routes),total=report()
  for(const key of keys)for(const dir of [1,-1]){
    const row=auditStructures(key,dir)
    console.log(JSON.stringify(row))
    for(const k of Object.keys(total.counts))total.counts[k]+=row.counts[k]
    total.failed+=row.failed
  }
  console.error(JSON.stringify({routes:keys.length,directions:keys.length*2,...total.counts,failed:total.failed}))
  if(total.failed)process.exitCode=1
}
