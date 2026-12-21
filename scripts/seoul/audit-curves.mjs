// node scripts/seoul/audit-curves.mjs [--services] [--base DIR] [--spots] [K7 Kl ...]
// Horizontal alignment of every playable road, before and after the rail is
// fitted to the map. "Before" is the plain weighted average of the map, or
// the Course of another checkout with --base. One JSON line per alignment,
// totals on stderr. With --spots one line per place that needs a look:
//   kink   curvature changes faster than 1/8000 m^-2 over 20 m
//   swerve opposite bends of under 4 degrees that undo each other within 240 m
//   tight  radius under 250 m away from a platform
// These are comparison bins, not railway limits.
import {readFileSync,readdirSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {pathToFileURL} from 'node:url'
import {resolve} from 'node:path'
import db from '../../public/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {guroLocal} from '../../src/seoul/guro-profile.ts'

const options=process.argv.slice(2)
const take=name=>{const i=options.indexOf(name);return i<0?undefined:options.splice(i,2)[1]}
const base=take('--base')
const older=base?{...await import(pathToFileURL(resolve(base,'src/course.ts'))),...await import(pathToFileURL(resolve(base,'src/seoul/network.ts')))}:undefined
const keys=options.filter(key=>!key.startsWith('--')),listing=options.includes('--spots')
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
const step=2,degree=Math.PI/180
function shape(c){
  const n=Math.floor(c.length/step),k=new Float64Array(n+1)
  let yaw=c.frame(0).yaw
  const h=new Float64Array(n+1)
  for(let i=0;i<=n;i++){
    const y=c.frame(i*step).yaw
    yaw+=Math.atan2(Math.sin(y-yaw),Math.cos(y-yaw));h[i]=yaw
  }
  for(let i=2;i+2<=n;i++)k[i]=(h[i+2]-h[i-2])/(4*step)
  const arcs=[],spots=[]
  let arc,variation=0,sharp=0,peak=0,least=Infinity
  let kink,tight
  for(let i=7;i+7<=n;i++){
    const d=i*step,change=Math.abs(k[i+5]-k[i-5])/20,r=1/Math.max(1e-6,Math.abs(k[i]))
    variation+=Math.abs(k[i]-k[i-1]);peak=Math.max(peak,change);least=Math.min(least,r)
    if(change>1/8000){
      sharp++
      if(!kink||d-kink.to>60)spots.push(kink={kind:'kink',from:d,to:d,value:0})
      kink.to=d
      if(change>kink.value){kink.value=change;kink.at=d}
    }
    const s=c.nearest(d)
    if(r<250&&Math.abs(d-s.d)>s.half){
      if(!tight||d-tight.to>60)spots.push(tight={kind:'tight',from:d,to:d,value:Infinity})
      tight.to=d
      if(r<tight.value){tight.value=r;tight.at=d}
    }
    const sign=Math.abs(k[i])<1/8000?0:Math.sign(k[i])
    if(!sign)continue
    if(arc?.sign===sign&&d-arc.to<16){arc.to=d;arc.turn+=Math.abs(k[i])*step}
    else arcs.push(arc={sign,from:d,to:d,turn:Math.abs(k[i])*step})
  }
  let swerves=0
  const bends=arcs.filter(a=>a.turn>.4*degree)
  for(let i=1;i<bends.length;i++){
    const a=bends[i-1],b=bends[i]
    if(a.sign!==b.sign&&b.from-a.to<40&&b.to-a.from<240&&Math.min(a.turn,b.turn)<4*degree){
      swerves++
      spots.push({kind:'swerve',from:a.from,to:b.to,at:(a.to+b.from)/2,value:Math.min(a.turn,b.turn)/degree})
    }
  }
  return {km:c.length/1000,variation,sharp:sharp*step,peak,least,swerves,spots}
}
const total={cases:0,km:0,before:{variation:0,sharp:0,swerves:0},after:{variation:0,sharp:0,swerves:0},maxOffset:0,errors:0}
const round=(x,n=2)=>+x.toFixed(n)
for(const {key,dir,start,booking} of journeys()){
  const {tracks,plan}=departure(db,key,start,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  let old
  if(older){
    const j=older.departure(structuredClone(db),key,start,dir,booking)
    old=new older.Course(j.plan.line,dir,j.tracks)
  }else old=new Course(plan.line,dir,tracks,{smoothCurves:false})
  if(c.stations.some((s,i)=>!base&&s.d!==old.stations[i].d))total.errors++
  const a=shape(old),b=shape(c)
  let offset=0,offsetAt=0
  if(Math.abs(c.length-old.length)<1e-6)for(let d=0;d<c.length;d+=2){
    const p=old.frame(d),q=c.frame(d),r=Math.hypot(p.x-q.x,p.z-q.z)
    if(!Number.isFinite(r))total.errors++
    if(r>offset){offset=r;offsetAt=d}
  }
  const place=d=>{
    const s=c.before(d),t=c.stations[s.index+1]
    return s.stop.name+(t?'→'+t.stop.name+' '+Math.round(d-s.d)+' m':'')
  }
  const type=booking?.run[1]??'free'
  total.cases++;total.km+=b.km;total.maxOffset=Math.max(total.maxOffset,offset)
  for(const [t,m] of [[total.before,a],[total.after,b]]){t.variation+=m.variation;t.sharp+=m.sharp;t.swerves+=m.swerves}
  const summary=m=>({perKm:round(m.variation*1000/m.km),sharp:m.sharp,peak:round(m.peak*1e4),radius:Math.round(m.least),swerves:m.swerves})
  if(listing)for(const s of b.spots){
    const p=c.frame(s.at)
    console.log(JSON.stringify({key,dir,type,kind:s.kind,at:Math.round(s.at),length:Math.round(s.to-s.from),
      value:round(s.kind==='kink'?s.value*1e4:s.value,1),where:place(s.at),station:Math.abs(c.nearest(s.at).d-s.at)<=c.nearest(s.at).half,
      tunnel:c.tunnel(s.at),x:Math.round(p.x),z:Math.round(p.z)}))
  }else console.log(JSON.stringify({key,dir,type,km:round(b.km,1),before:summary(a),after:summary(b),offset:round(offset),shifted:place(offsetAt)}))
}
console.error(JSON.stringify(total,(k,v)=>typeof v==='number'?round(v):v))
if(!total.cases||total.errors)process.exitCode=1
