// node scripts/seoul/audit-ocs.mjs [K9 Kf ...]
// Probe the driver's road at the same wire vertices and attachment points
// used by the renderer. Distances are simulated route metres, not survey data.
import db from '../../public/data/seoul.json' with {type:'json'}
import {departure,routes} from '../../src/seoul/network.ts'
import {Course} from '../../src/course.ts'
import {contactRun,gapAt} from '../../src/scene/way.ts'
import {overhead,support,supports} from '../../src/scene/catenary.ts'
import {cheongdamRoofEnd,coveredCheongdam,spans} from '../../src/scene/bridges.ts'
import {rigidSection} from '../../src/scene/rigid-ocs.ts'
import {gwangmyeongLayout,hallWires} from '../../src/scene/gwangmyeong.ts'
import {sharedRoute} from '../../src/seoul/track-spacing.ts'

const axis=()=>0
export function auditCourse(key,dir){
  const start=dir>0?0:(db[key]??db.K9).stops.length-1
  const {plan,tracks}=departure(db,key,start,dir)
  return new Course(plan.line,dir,tracks)
}

export function cuts(c){
  const edges=new Set([0,c.length])
  const add=d=>{if(d>0&&d<c.length)edges.add(d)}
  c.track.zones.forEach(([d,tunnel],i,zones)=>{if(i&&zones[i-1][1]!==tunnel)add(d)})
  for(const st of c.stations){
    add(st.d-st.half)
    add(st.d+st.half)
    if(st.stop.code==='P144-1'){
      const hall=gwangmyeongLayout(st.d,c.dir)
      add(hall.start)
      add(hall.end)
    }
  }
  if(c.line.code==='K7')for(const s of spans(c)){
    add(s.a)
    add(s.b)
    add(cheongdamRoofEnd(c,s))
  }
  return [...edges].sort((a,b)=>a-b)
}

// Read the underside of the copper profile. Batch.sweep applies the local
// track roll about each separate axis only when its banked flag is set.
export function wireGeometry(c,a,z,road=axis){
  const h=c.line.train.wire,points=[],clips=[]
  const st=c.nearest((a+z)/2)
  const hall=st.stop.code==='P144-1'&&gwangmyeongLayout(st.d,c.dir)
  const b={
    course:c,frame:d=>c.frame(d),coord:(d,x,y)=>({d,x,y}),
    rod(_key,p,q,r){
      if(r!==.013)return
      if(!points.length)points.push({...p,y:p.y-r})
      points.push({...q,y:q.y-r})
    },
    sweep(key,start,end,profile,_color,_tile,step=3.2,shift,_,banked){
      if(key!=='steel'||points.length)return
      const y=Math.min(...profile.map(p=>p[1]))
      if(y>h+.5)return
      const edge=profile.filter(p=>p[1]===y)
      const local=edge.reduce((sum,p)=>sum+p[0],0)/edge.length
      if(Math.abs(local)>.1)return
      if(hall&&Math.abs((shift?.(start)??0)-road(start))>.001)return
      const count=Math.ceil((end-start)/step)
      for(let i=0;i<=count;i++){
        const d=start+(end-start)*i/count
        const roll=banked?c.frame(d).roll*c.layoutSign(d):0
        points.push({d,x:(shift?.(d)??0)+local*Math.cos(roll)-y*Math.sin(roll),
          y:y*Math.cos(roll)+local*Math.sin(roll)})
      }
    },
    box(_key,d,x,y,w,height){
      if(y>h+.09&&y<h+.19&&w>=.15&&w<.3&&height<.1)clips.push({d,x,y})
    },
    pole(){},place(){}
  }
  if(hall&&a>=hall.start&&z<=hall.end){
    hallWires(b,hall)
    // The hall is one station mesh. Interpolate its contact at the audit cuts.
    const at=d=>{
      const i=Math.max(1,points.findIndex(q=>q.d>=d-1e-8))
      const p=points[i-1],q=points[i],t=(d-p.d)/(q.d-p.d)
      return {d,x:p.x+(q.x-p.x)*t,y:p.y+(q.y-p.y)*t}
    }
    return {points:[at(a),...points.filter(p=>a+1e-8<p.d&&p.d<z-1e-8),at(z)],clips}
  }
  contactRun(b,a,z,road)
  return {points,clips}
}

// Invert the coach's YXZ pose, including bogie chord and grade. The two
// 1.511 m wide strips are at z+0.185 +/-0.14 in train/equipment.ts.
// Longitudinal correction puts the wire point in the strip cross-section.
function strip(c,p,q,z){
  const x=q.x*c.layoutSign(q.d)
  let centre=q.d+z,lat,up
  for(let i=0;i<2;i++){
    const car=c.coach(centre)
    const dx=p.x-p.dz*x-car.x,dz=p.z+p.dx*x-car.z
    const vertical=p.y+q.y-car.y,back=-dx*car.dx-dz*car.dz
    const localY=Math.cos(car.pitch)*vertical+Math.sin(car.pitch)*back
    const localX=-dx*car.dz+dz*car.dx
    lat=localX*Math.cos(car.roll)+localY*Math.sin(car.roll)
    up=localY*Math.cos(car.roll)-localX*Math.sin(car.roll)
    centre+=z-(back*Math.cos(car.pitch)-vertical*Math.sin(car.pitch))
  }
  return {lat:Math.abs(lat),gap:Math.abs(up-c.line.train.wire)}
}

// Common wayside supports only. Dedicated yard and bridge structures have
// their own tests. Count only a rendered shoe, never an omitted support.
function fittings(c,d){
  const p=overhead(c,d,0),gap=gapAt(c,d)
  let delta=Infinity
  const b={course:c,coord(){},rod(){},place(){},
    box(_key,_u,x,y,w){
      if(w===.096)delta=Math.min(delta,Math.hypot(p.x-x,p.y+.041-y))
    }}
  support(b,d,c.track.sections&&sharedRoute(c,d)?[0]:[0,gap],-2.6,gap+2.6)
  return delta
}

export function audit(c){
  const key=c.line.code,dir=c.dir,h=c.line.train.wire
  const result={key,dir,vertices:0,joints:0,gaps:0,clips:0,poles:0,misses:0}
  if(!h)return {...result,overhead:false}
  const mark=(name,value,d)=>{
    if(!result[name]||value>result[name].mm)result[name]={mm:value,d}
  }
  const edges=cuts(c)
  let previous
  for(let i=1;i<edges.length;i++){
    const begin=edges[i-1],end=edges[i]
    for(let a=begin;a<end;){
      const z=Math.min(a+65,end)
      const {points,clips}=wireGeometry(c,a,z)
      if(!points.length)throw Error('Missing wire '+key+' '+dir+' at '+a)
      const first=points[0]
      if(previous){
        const error=Math.hypot(previous.x-first.x,previous.y-first.y,previous.d-first.d)
        mark('joint',error,a)
        result.joints++
        if(error>.001)result.gaps++
      }
      previous=points.at(-1)
      for(const q of points){
        result.vertices++
        const frame=c.frame(q.d),angle=frame.roll*c.layoutSign(q.d)
        mark('height',Math.abs(q.y*Math.cos(angle)-q.x*Math.sin(angle)-h),q.d)
        for(const offset of [.045,.325]){
          const shoe=strip(c,frame,q,-c.line.train.length/2+2.63+offset)
          mark('side',shoe.lat,q.d)
          mark('shoe',shoe.gap,q.d)
          if(shoe.lat>1.511/2)result.misses++
        }
      }
      for(const q of clips){
        const angle=c.frame(q.d).roll*c.layoutSign(q.d)
        mark('clip',Math.abs(q.x*Math.cos(angle)+q.y*Math.sin(angle)),q.d)
        result.clips++
      }
      a=z
    }
  }
  supports(0,c.length,d=>{
    if(c.tunnel(d)||coveredCheongdam(c,d)||rigidSection(c,d))return
    const error=fittings(c,d)
    if(!Number.isFinite(error))return
    result.poles++
    mark('pole',error,d)
  })
  for(const value of Object.values(result))if(typeof value==='object'){
    value.mm=+(value.mm*1000).toFixed(3)
    value.d=+value.d.toFixed(2)
  }
  return result
}

if(import.meta.main){
  const selected=process.argv.slice(2)
  for(const key of selected.length?selected:Object.keys(routes))for(const dir of [1,-1]){
    const result=audit(auditCourse(key,dir))
    console.log(JSON.stringify(result))
    if(result.gaps||result.misses||result.height?.mm>1||result.pole?.mm>1||result.clip?.mm>1)process.exitCode=1
  }
}
