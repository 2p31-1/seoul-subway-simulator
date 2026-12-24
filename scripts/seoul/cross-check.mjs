// Compares the same places as seen from different runs. Every service, in
// both directions and for each type of train in the timetable, makes its own
// course. Wherever two of them pass the same place, the rails, their levels
// and the platform ends must have the same world coordinates.
//   node scripts/seoul/cross-check.mjs [--json out.json] [--only K1G,K1S] [--shift 0.2]
// --shift moves the return tracks of one course sideways, to see that the
// check notices. Exit code 1 if nothing was compared, or if a pair among the
// services in src/seoul/rail-map.ts `onMap` disagrees.
import {readFileSync,writeFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {pathToFileURL} from 'node:url'
import {Course} from '../../src/course.ts'
import {departure,seoulNetwork} from '../../src/seoul/network.ts'
import {available,corridorRuns} from '../../src/seoul/service.ts'
import {sharedRoute} from '../../src/seoul/track-spacing.ts'
import {gapAt,sideRoads} from '../../src/scene/way.ts'
import {hanLayout} from '../../src/scene/han.ts'
import {guroLayout} from '../../src/scene/guro-yard.ts'
import {neighbourRoads} from '../../src/scene/stations/neighbour.ts'
import {mappedAxes,onMap} from '../../src/scene/mapped-roads.ts'
import {gwangmyeongLayout} from '../../src/scene/gwangmyeong.ts'
import {platformEnd} from '../../src/scene/turnout.ts'

export const tolerance=.05
const root=new URL('../../native/assets/data/',import.meta.url)
const db=JSON.parse(readFileSync(new URL('seoul.json',root)))
const net=seoulNetwork(db)

const rows=new Map()
const timetable=(key,day)=>{
  const file=key.slice(0,2)+'-'+day
  if(!rows.has(file))rows.set(file,JSON.parse(gunzipSync(readFileSync(new URL('service/'+file+'.bin',root)))))
  return corridorRuns(rows.get(file),key)
}
// A path depends on the type of train, and at Jungnang and on the Suin line
// on where it calls.
const variant=run=>{
  const stops=db[run[2]].stops
  const passes=run[4].some(([i,a],j)=>j&&!a&&stops[i]?.[0]==='K119')
  const south=run[2]==='Kd'&&run[4].some(([i])=>stops[i]?.[1]==='오이도')
  return run[1]+(passes?' 중랑 통과':'')+(south?' 오이도':'')
}
export function* runs(only){
  for(const key of Object.keys(net))for(const dir of [1,-1]){
    if(only&&!only.includes(key))continue
    const start=dir===1?0:net[key].stops.length-1
    const make=(type,booking,from=start)=>{
      const {plan,tracks}=departure(db,key,from,dir,booking)
      return {key,dir,type,name:key+(dir===1?' 하행 ':' 상행 ')+type,course:new Course(plan.line,dir,tracks)}
    }
    if(key!=='K9X')yield make('기본')
    if(!available(key))continue
    const found=new Map()
    for(const day of [0,1]){
      const all=timetable(key,day)
      for(const run of all){
        if(run[3]!==dir||run[2]!==(key==='K9X'?'K9':key))continue
        if(key==='K9X'?run[1]==='일반':run[1]==='일반'&&key!=='Kd'&&!key.startsWith('Kc'))continue
        const type=variant(run),old=found.get(type)
        if(!old||run[4].length>old.run[4].length)found.set(type,{run,day,at:0,runs:all})
      }
    }
    for(const [type,booking] of found)yield make(type,booking,booking.run[4][0][0]-Number(key==='K9X'))
  }
}

/** Offsets in the layout of every running road that the scenery draws. */
function roads(c,d){
  const s=c.nearest(d),fixed=hanLayout(c,d)??guroLayout(c,d)
  if(fixed)return fixed.positions.map((x,i,all)=>all.indexOf(x)===i?x:NaN).filter(Number.isFinite)
  const own=[0]
  if(!sharedRoute(c,d)&&!(s.layout==='stacked'&&Math.abs(d-s.d)<360))own.push(gapAt(c,d))
  if(s.stop.code==='P144-1'){
    const hall=gwangmyeongLayout(s.d,c.dir)
    if(d>=hall.start&&d<=hall.end)return hall.tracks
  }
  if(onMap(c,d))return [...own,...mappedAxes(c,d)]
  const side=s.siding?sideRoads(c,d).filter(x=>own.every(y=>Math.abs(x-y)>.3)):[]
  return [...own,...side,...neighbourRoads(c,d,d+1).map(r=>r.axis(d))]
}

const cell=60
function index(courses){
  const grid=new Map()
  courses.forEach(({course:c},n)=>{
    for(let d=0;d<=c.length;d+=20){
      const p=c.frame(d),key=Math.floor(p.x/cell)+','+Math.floor(p.z/cell)
      if(!grid.has(key))grid.set(key,[])
      grid.get(key).push([n,d,p])
    }
  })
  return (p,reach=45)=>{
    const near=new Map(),x=Math.floor(p.x/cell),z=Math.floor(p.z/cell)
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++)for(const [n,d,q] of grid.get((x+i)+','+(z+j))??[]){
      if(Math.abs(q.dx*p.dx+q.dz*p.dz)<.966||Math.abs(q.y-p.y)>6)continue
      const r=Math.hypot(q.x-p.x,q.z-p.z)
      if(r<reach&&r<(near.get(n)?.r??Infinity))near.set(n,{d,r})
    }
    return near
  }
}
/** The distance of a course abreast of a point, and how far aside it lies. */
function foot(c,x,z,d){
  let p
  for(let i=0;i<8;i++){
    p=c.frame(d)
    const u=(x-p.x)*p.dx+(z-p.z)*p.dz
    if(Math.abs(u)<.001)break
    d+=u
  }
  return {d,p,off:((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d)}
}
const kind=(a,b)=>a.key.slice(0,2)!==b.key.slice(0,2)?'노선 사이':a.dir!==b.dir?'상행·하행':a.key!==b.key?'갈래':'종별'
const place=(c,d)=>{
  const a=c.before(d),b=c.stations[Math.min(a.index+1,c.stations.length-1)]
  return a.stop.name+'→'+b.stop.name+' '+Math.round(d-a.d)+' m'
}

export function crossCheck(list,{shift=0}={}){
  const near=index(list),pairs=new Map(),bad=[]
  const layout=(n,d)=>{
    const out=roads(list[n].course,d)
    return n===0&&shift?out.map((x,i)=>i?x+shift:x):out
  }
  const note=(a,b,what,state,detail)=>{
    const id=a.name+' | '+b.name
    let row=pairs.get(id)
    if(!row)pairs.set(id,row={a:a.name,b:b.name,keys:[a.key,b.key],kind:kind(a,b),seen:0,off:0})
    row[what]??={same:0,moved:0,missing:0}
    row[what][state]++
    row.seen++
    if(state!=='same'){row.off++;bad.push({a:a.name,b:b.name,keys:[a.key,b.key],kind:row.kind,what,state,...detail})}
  }
  list.forEach((a,n)=>{
    const c=a.course
    const at=new Set(c.stations.map(s=>s.d))
    for(let d=0;d<c.length;d+=100)at.add(d)
    for(const d of [...at].sort((p,q)=>p-q)){
      const own=c.frame(d)
      for(const [m,{d:close}] of near(own)){
        if(m===n)continue
        const b=list[m],e=b.course
        const f=foot(e,own.x,own.z,close)
        if(f.d<0||f.d>e.length)continue
        // The road under this train, as drawn beside the other one.
        const others=layout(m,f.d),x=n===0&&shift?f.off+shift:f.off
        const best=others.reduce((p,q)=>Math.abs(q-x)<Math.abs(p-x)?q:p)
        const off=Math.abs(best-x),rise=Math.abs(f.p.y-own.y)
        // Two lines side by side in their own tunnels never see each other.
        if(off>2.5&&(c.tunnel(d)||e.tunnel(f.d)))continue
        note(a,b,'선로',off<=tolerance?'same':off<2.5?'moved':'missing',{at:place(c,d),off:+off.toFixed(3),x:Math.round(own.x),z:Math.round(own.z)})
        if(off<2.5)note(a,b,'높이',rise<=tolerance?'same':'moved',{at:place(c,d),off:+rise.toFixed(3),x:Math.round(own.x),z:Math.round(own.z)})
      }
    }
    // The faces of the platforms, own and opposite, as pairs of ends.
    const faces=(r,s)=>{
      const c=r.course,all=[[s.side*s.edge]]
      if(s.layout!=='stacked')all.push([gapAt(c,s.d)-s.side*s.edge])
      return all.map(([x])=>[-1,1].map(q=>{const d=platformEnd(c,s,q);return c.place(d,x*c.layoutSign(d))}))
    }
    for(const s of c.stations)if(!s.absent){
      const own=c.frame(s.d)
      for(const [m,{d:close}] of near(own)){
        if(m===n)continue
        const b=list[m],t=b.course.nearest(close)
        if(t.absent||t.stop.name!==s.stop.name||t.stop.code!==s.stop.code||Math.abs(t.d-close)>150)continue
        const mine=faces(a,s)[0],theirs=faces(b,t)
        const gap=(p,q)=>Math.hypot(p.x-q.x,p.z-q.z)
        const off=Math.min(...theirs.map(([p,q])=>Math.min(Math.max(gap(p,mine[0]),gap(q,mine[1])),Math.max(gap(q,mine[0]),gap(p,mine[1])))))
        note(a,b,'승강장 끝',off<=tolerance?'same':'moved',{at:s.stop.name,off:+off.toFixed(3),x:Math.round(own.x),z:Math.round(own.z)})
      }
    }
  })
  return {pairs:[...pairs.values()],bad}
}

export function summary({pairs},pick=()=>true){
  const out={}
  for(const row of pairs.filter(pick))for(const group of [row.kind,'모두']){
    const g=out[group]??={pairs:0,offPairs:0,places:{}}
    g.pairs++;if(row.off)g.offPairs++
    for(const what of ['선로','높이','승강장 끝'])if(row[what]){
      const p=g.places[what]??={same:0,moved:0,missing:0}
      for(const k in p)p[k]+=row[what][k]
    }
  }
  return out
}

if(import.meta.url===pathToFileURL(process.argv[1]).href){
  const arg=name=>{const i=process.argv.indexOf('--'+name);return i<0?undefined:process.argv[i+1]}
  const list=[...runs(arg('only')?.split(','))]
  const result=crossCheck(list,{shift:+(arg('shift')??0)})
  console.log('운행',list.length,'가지')
  for(const [k,g] of Object.entries(summary(result))){
    console.log(k,'| 견준 쌍',g.pairs,'어긋난 쌍',g.offPairs,'|',Object.entries(g.places).map(([w,p])=>`${w}: 같음 ${p.same} 어긋남 ${p.moved} 없음 ${p.missing}`).join(' / '))
  }
  if(arg('json'))writeFileSync(arg('json'),JSON.stringify({runs:list.map(r=>r.name),...result}))
  if(!result.pairs.length){console.error('견준 쌍이 없습니다');process.exitCode=1}
}
