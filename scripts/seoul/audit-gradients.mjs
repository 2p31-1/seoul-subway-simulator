// node scripts/seoul/audit-gradients.mjs [--profile] [K1 ...] > gradients.jsonl
import {readdirSync,readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure,routes} from '../../src/seoul/network.ts'
import {guroLocal} from '../../src/seoul/guro-profile.ts'
import {Course} from '../../src/course.ts'

const profile=process.argv.includes('--profile')
const prefixes=process.argv.slice(2).filter(p=>p!=='--profile')
const selected=key=>!prefixes.length||prefixes.some(p=>key.startsWith(p))
const limit=35
let cases=0,samples=0,errors=0,peak=0

// Include every possible cut of the circular line and both entries to Eungam.
function* journeys(){
  for(const key of Object.keys(routes).filter(selected)){
    for(const dir of [1,-1]){
      if(key==='K2'){
        for(let start=0;start<db[key].forward.length;start++)yield {key,dir,start}
      }else{
        const end=key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
        yield {key,dir,start:dir===1?0:end}
      }
    }
  }
  // In addition to free runs, sample one booking for each alignment choice.
  // Suin–Bundang expresses use a separate southern path when serving Oido.
  const directory=new URL('../../native/assets/data/service/',import.meta.url)
  const seen=new Set()
  for(const file of readdirSync(directory).filter(f=>f.endsWith('.bin')).sort()){
    const runs=JSON.parse(gunzipSync(readFileSync(new URL(file,directory))))
    for(const run of runs){
      const [,type,key,dir,rows]=run
      if(!selected(key)||type==='일반'&&!guroLocal({run}))continue
      const south=key==='Kd'&&rows.some(([i])=>db[key].stops[i][1]==='오이도')
      const id=JSON.stringify([key,type,dir,south])
      if(seen.has(id))continue
      seen.add(id)
      yield {key,dir,start:rows[0][0],booking:{run,runs,day:Number(file[3]),at:0}}
    }
  }
}

function audit({key,dir,start,booking}){
  const {plan,tracks}=departure(db,key,start,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  const points=c.track.profile
  if(!Number.isFinite(c.length)||c.length<=0||points[0][0]!==0||points.at(-1)[0]!==c.length)
    throw Error('Invalid profile extent')
  const result={key,dir,start,type:booking?.run[1]??'free',train:booking?.run[0],length:c.length}
  let slope=0,at=0
  for(let i=1;i<points.length;i++){
    const [a,y,r]=points[i-1],[b,z,s]=points[i]
    const run=b-a-r-s
    if(!(r>=0&&s>=0&&run>0))throw Error('Overlapping platforms at '+a)
    // The derivative of elevation() reaches its maximum on the straight
    // segment between the two parabolic easements, even for sub-metre runs.
    const grade=1000*(z-y)/(run-Math.min(70,run*.145))
    if(!Number.isFinite(grade))throw Error('Invalid gradient at '+a)
    if(Math.abs(grade)>Math.abs(slope)){slope=grade;at=(a+r+b-s)/2}
  }
  let simulated=0,position=0
  const count=Math.ceil(c.length)+1
  for(let i=0;i<count;i++){
    const d=Math.min(i,c.length)
    const grade=c.grade(d)*1000
    if(!Number.isFinite(grade))throw Error('Invalid simulation gradient at '+d)
    if(Math.abs(grade)>Math.abs(simulated)){simulated=grade;position=d}
  }
  const station=c.before(at).index
  const section=c.stations.slice(station,station+2).map(s=>s.stop.name)
  const maximum=Math.max(Math.abs(slope),Math.abs(simulated))
  samples+=count
  peak=Math.max(peak,maximum)
  if(maximum>limit)errors++
  if(profile){
    const names=new Map(c.stations.map(s=>[s.d,s.stop.name]))
    result.points=points.map(([d,y,half])=>[d,y,half,names.get(d)??null])
  }
  console.log(JSON.stringify({...result,section,slope,at,simulated,position,ok:maximum<=limit}))
}

for(const journey of journeys()){
  cases++
  try{audit(journey)}
  catch(error){
    errors++
    const {key,dir,start,booking}=journey
    console.log(JSON.stringify({key,dir,start,train:booking?.run[0],ok:false,error:error.message}))
  }
}
console.error(JSON.stringify({cases,samples,peak,limit,errors}))
if(!cases||errors)process.exitCode=1
