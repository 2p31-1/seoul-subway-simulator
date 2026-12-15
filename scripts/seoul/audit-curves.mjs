// node scripts/seoul/audit-curves.mjs [--services] [K7 Kl ...]
// JSON lines for each alignment, with totals on stderr. Both passes use
// the same joined timetable path. Count two-metre samples, not unique
// bends. Heading change is in degrees per four metres, curvature slope
// in m^-2. The thresholds are comparison bins, not railway limits.
import {readFileSync,readdirSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../public/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {gapAt} from '../../src/scene/way.ts'
import {guroLocal} from '../../src/seoul/guro-profile.ts'

const options=process.argv.slice(2),keys=options.filter(key=>!key.startsWith('--'))
const selected=key=>!keys.length||keys.includes(key)
function* journeys(){
  for(const key of Object.keys(routes).filter(selected)){
    const end=key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
    for(const dir of [1,-1])yield {key,dir,start:dir===1||key==='K2'?0:end}
  }
  if(!options.includes('--services'))return
  const url=new URL('../../public/data/service/',import.meta.url),seen=new Set()
  for(const file of readdirSync(url).filter(f=>f.endsWith('.bin')).sort()){
    const runs=JSON.parse(gunzipSync(readFileSync(new URL(file,url))))
    for(const run of runs){
      const [,type,key,dir,stops]=run
      if(!selected(key)||type==='일반'&&!guroLocal({run}))continue
      const branch=key==='Kd'&&stops.some(([i])=>db[key].stops[i][1]==='오이도')
      const pass=key.startsWith('Kc')&&stops.some(([i,arrival],j)=>j>0&&!arrival&&db[key].stops[i][0]==='K119')
      const id=JSON.stringify([key,type,dir,branch,pass])
      if(seen.has(id))continue
      seen.add(id)
      yield {key,dir,start:stops[0][0],booking:{run,runs:[],day:Number(file.at(-5)),at:0}}
    }
  }
}
function metrics(){
  return {samples:0,moved:0,maxOffset:0,peakDegrees:0,afterDegrees:0,peakSlope:0,afterSlope:0,
    sharp:0,afterSharp:0,rapid:0,afterRapid:0}
}

const all=metrics(),tunnel=metrics(),outside=metrics()
let cases=0,errors=0
function audit({key,dir,start,booking}){
  const {tracks,plan}=departure(db,key,start,dir,booking)
  const old=new Course(plan.line,dir,tracks,{smoothCurves:false})
  const c=new Course(plan.line,dir,tracks)
  const data=metrics()
  const mismatched=c.stations.some((s,i)=>s.d!==old.stations[i].d||Math.abs(s.edge-old.stations[i].edge)>1e-9)
  if(c.length!==old.length||mismatched)errors++
  let peakAt=0,offsetAt=0
  for(let d=2;d<c.length-2;d+=2){
    const p=old.frame(d),q=c.frame(d),offset=Math.hypot(p.x-q.x,p.z-q.z)
    const deg=Math.abs(old.frame(d+2).yaw-old.frame(d-2).yaw)*180/Math.PI
    const after=Math.abs(c.frame(d+2).yaw-c.frame(d-2).yaw)*180/Math.PI
    const slope=Math.abs(old.curvature(d+2)-old.curvature(d-2))/4
    const next=Math.abs(c.curvature(d+2)-c.curvature(d-2))/4
    if(deg>data.peakDegrees)peakAt=d
    if(offset>data.maxOffset)offsetAt=d
    if(!Number.isFinite(offset+after+next)||q.y!==p.y||p.pitch!==q.pitch||gapAt(c,d)!==gapAt(old,d))errors++
    if(offset>.001){
      const station=c.nearest(d)
      if(Math.abs(station.d-d)<=station.half||c.track.water.some(([a,b])=>d>=a&&d<=b))errors++
    }
    for(const m of [data,all,c.tunnel(d)?tunnel:outside]){
      m.samples++
      if(offset>.001)m.moved++
      m.maxOffset=Math.max(offset,m.maxOffset)
      m.peakDegrees=Math.max(m.peakDegrees,deg)
      m.afterDegrees=Math.max(m.afterDegrees,after)
      m.peakSlope=Math.max(m.peakSlope,slope)
      m.afterSlope=Math.max(m.afterSlope,next)
      if(deg>2)m.sharp++
      if(after>2)m.afterSharp++
      if(slope>.00025)m.rapid++
      if(next>.00025)m.afterRapid++
    }
  }
  const station=d=>c.nearest(d).stop.name
  console.log(JSON.stringify({key,dir,type:booking?.run[1]??'free',train:booking?.run[0],peakAt,near:station(peakAt),offsetAt,
    shifted:station(offsetAt),...data}))
}
for(const item of journeys()){audit(item);cases++}
console.error(JSON.stringify({cases,all,tunnel,outside,errors}))
if(!cases||errors)process.exitCode=1
