// node scripts/seoul/audit-rail-ground.mjs [--express] [--osm] [K1 K4 ...] > rail.jsonl
// --osm needs the same .cache/korea.osm.pbf and Python osmium as extract.py.
// Use PYTHON=.venv/bin/python when the environment is not activated.
// Probe open-line supports. Platforms, custom river bridges and large yards
// are reported separately, outside the earthwork and pier clearance counts.
import {readFileSync,readdirSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {spawnSync} from 'node:child_process'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {Course} from '../../src/course.ts'
import {decodeCover} from '../../src/seoul/cover.ts'
import {departure,routes} from '../../src/seoul/network.ts'
import {guroLocal} from '../../src/seoul/guro-profile.ts'
import {Clearance} from '../../src/scene/clearance.ts'
import {roadGrade} from '../../src/scene/road-grade.ts'
import {bridgeRoads,SeoulLand} from '../../src/scene/seoul-land.ts'
import {Batch} from '../../src/scene/geometry.ts'
import {spans} from '../../src/scene/bridges.ts'
import {platformEnd,turnoutEnd} from '../../src/scene/turnout.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {viaduct} from '../../src/scene/way.ts'
import {namwiryeApproach} from '../../src/scene/namwirye.ts'
import {yeongjongSpan} from '../../src/scene/yeongjong.ts'
import {arexWestCuts} from '../../src/scene/arex-west.ts'
import {getGaebong} from '../../src/scene/gyeongin-station.ts'
import {gwangmyeongLayout} from '../../src/scene/gwangmyeong.ts'
import {gyeongwonCuts} from '../../src/scene/gyeongwon-river.ts'
import {railDecks} from '../../src/scene/rail-ground.ts'
import {guroLayout,guroLimits} from '../../src/scene/guro-yard.ts'
import {guroBounds} from '../../src/scene/guro-junction.ts'
import {guilLimits} from '../../src/scene/guil.ts'
import {oryuSection,oryuLimits} from '../../src/scene/oryu-yard.ts'
import {incheonStart} from '../../src/scene/incheon-terminal.ts'
import {hanLayout,onHan} from '../../src/scene/han.ts'
import {yongsanNorthAxes,yongsanNorthYard} from '../../src/scene/yongsan-north-yard.ts'

const args=process.argv.slice(2)
const keys=args.filter(k=>!k.startsWith('--'))
const selected=key=>!keys.length||keys.includes(key)
const bytes=name=>gunzipSync(readFileSync(new URL('../../native/assets/data/seoul-'+name+'.bin',import.meta.url)))
const [source]=JSON.parse(bytes('streets')),yards=JSON.parse(bytes('yards'))
const raster=JSON.parse(bytes('dem')),cover=decodeCover(Uint8Array.from(bytes('cover')).buffer)
const round=x=>Math.round(x*100)/100

// Use only closely aligned rails. An untagged way is not proof of a bank.
function mapRails(){
  const python=`
import osmium as o,json
types=['rail','subway','light_rail','monorail','maglev']
ways=o.FileProcessor('.cache/korea.osm.pbf').with_locations().with_filter(o.filter.EntityFilter(o.osm.WAY))
for way in ways.with_filter(o.filter.TagFilter(*[('railway',t) for t in types])):
    try:
        points=[[round((p.lon-126.978)*88400,2),round((37.566-p.lat)*110990,2)] for p in way.nodes]
    except o.InvalidLocationError:
        continue
    if not points or max(map(abs,points[0]))>110000:continue
    tag=next((k for k in ['bridge','tunnel','embankment'] if way.tags.get(k,'no')!='no'),'untagged')
    print(json.dumps([way.id,tag,points]))
`
  const out=spawnSync(process.env.PYTHON??'python3',['-c',python],{encoding:'utf8',maxBuffer:64*1024*1024})
  if(out.status!==0)throw Error(out.stderr||out.error)
  const grid=new Map()
  for(const line of out.stdout.trim().split('\n')){
    const [way,tag,points]=JSON.parse(line)
    for(let i=1;i<points.length;i++){
      const [x,z]=points[i-1],[u,v]=points[i],dx=u-x,dz=v-z,len=Math.hypot(dx,dz)
      if(!len)continue
      const item={way,tag,x,z,dx,dz,len}
      for(let j=Math.floor((Math.min(x,u)-12)/64);j<=Math.floor((Math.max(x,u)+12)/64);j++)
        for(let k=Math.floor((Math.min(z,v)-12)/64);k<=Math.floor((Math.max(z,v)+12)/64);k++){
          const key=j*65536+k
          if(!grid.has(key))grid.set(key,[])
          grid.get(key).push(item)
        }
    }
  }
  return p=>{
    let best=12,match
    for(const r of grid.get(Math.floor(p.x/64)*65536+Math.floor(p.z/64))??[]){
      const {x,z,dx,dz,len}=r
      if(Math.abs(p.dx*dx+p.dz*dz)<.94*len)continue
      const t=Math.min(1,Math.max(0,((p.x-x)*dx+(p.z-z)*dz)/len**2))
      const gap=Math.hypot(p.x-x-t*dx,p.z-z-t*dz)
      if(gap<best){best=gap;match=r}
    }
    return match
  }
}
const osm=args.includes('--osm')?mapRails():undefined

function* journeys(){
  for(const key of Object.keys(routes).filter(selected))for(const dir of [1,-1]){
    const start=dir===1||key==='K2'?0:key==='K9X'?db.K9.stops.length-2:db[key].stops.length-1
    yield {key,dir,start}
  }
  if(!args.includes('--express'))return
  const directory=new URL('../../native/assets/data/service/',import.meta.url),seen=new Set()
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

const kit={has:k=>k!=='Seoul foliage',ownSign(){},material:name=>({name})}
class Probe extends Batch{
  banks=[]
  piers=[]
  add(){}
  place(){}
  rod(){}
  sweep(key,a,z,profile,color,tile,step,axis,lum,bank,stretch,origin,height){
    // Concrete sound barriers and cutting walls may also extend below
    // the rail. Only the fitted foundation carries the track.
    if(key!=='stone'&&key!=='rail-bank'&&!(key==='cement'&&height))return
    const y=Math.min(...profile.map(p=>p[1]))
    // The gravel shoulder ends at the top of the grassed lower slope.
    // Only the lower edge of that slope is meant to touch the ground.
    if(key==='stone'&&y===-3.32&&!height)return
    if(y> -2.3||key!=='rail-bank'&&!profile.some(p=>p[1]> -1))return
    const parts=Math.ceil((z-a)/(step||3.2))
    for(const [x,h] of profile)if(h===y)this.banks.push((d,land)=>{
      if(d<a||d>z)return -Infinity
      // Batch.sweep joins its actual mesh vertices with straight segments.
      // Evaluating the height callback at d would miss an exposed edge
      // between vertices on opposite sides of a terrain triangle.
      const vertex=i=>{
        const s=a+(z-a)*i/parts
        return this.coord(s,(axis?.(s)??0)+x*(stretch?.(s)??1),height?.(s,x,y)??y)
      }
      const t=(d-a)*parts/(z-a),i=Math.min(parts-1,Math.floor(t))
      const point=vertex(i).lerp(vertex(i+1),t-i)
      return point.y-land.ground(point.x,point.z)
    })
  }
  box(key,d,x,y,w,h,l,yaw=0){
    if(y>=0)return
    if((key==='column'||key==='cement')&&w>=1.5&&h>=.5&&y+h/2<=-1.9&&l>1.4){
      this.piers.push({d,x,y:y-h/2,w,l})
    }else if(key==='cement'&&w===.42&&l>1&&Math.abs(y+h/2+1.26)<.01){
      // Retained walls of the AREX approach, segmented every 3 m.
      this.banks.push((at,land)=>{
        if(Math.abs(at-d)>l/2)return -Infinity
        const p=this.coord(d,x,y-h/2),f=this.course.frame(d)
        const u=(at-d)*Math.cos(yaw),v=-(at-d)*Math.sin(yaw)*this.course.layoutSign(d)
        return p.y-land.ground(p.x+u*f.dx-v*f.dz,p.z+u*f.dz+v*f.dx)
      })
    }
  }
}

function audit({key,dir,start,booking}){
  const {plan,tracks}=departure(db,key,start,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  const clearance=new Clearance(c),roads=bridgeRoads(c,source),land=new SeoulLand({},c,{},clearance)
  Object.assign(land,{roads,raster,cover,yards})
  land.shapeTerrain()
  land.roadSurface=roadGrade(c,land,clearance,roads)
  vergeLand.set(c,land)
  const probe=new Probe(c,kit),water=[...spans(c)]
  const turn=incheonStart(c),fork=guroBounds(c),guil=guilLimits(c),junction=getGaebong(c)
  const shuttle=key==='K1G'&&c.stations.find(s=>s.stop.code==='P144-1')
  const hall=shuttle&&gwangmyeongLayout(shuttle.d,c.dir)
  const sea=yeongjongSpan(c)
  if(sea)water.push(sea)
  const cuts=new Set([0,c.length,...guroLimits(c),...oryuLimits(c)])
  if(junction){cuts.add(junction.a);cuts.add(junction.z)}
  if(hall){cuts.add(hall.start);cuts.add(hall.end)}
  if(turn!==undefined)cuts.add(turn)
  if(key==='Kc')for(const d of gyeongwonCuts(c))cuts.add(d)
  if(key==='Ke')for(const d of arexWestCuts(c))cuts.add(d)
  for(let d=60;d<c.length;d+=60)cuts.add(d)
  for(const [d] of c.track.zones)cuts.add(d)
  for(const s of c.stations)for(const side of [-1,1]){
    cuts.add(platformEnd(c,s,side))
    if(s.siding)cuts.add(turnoutEnd(c,s,side))
    if(key.startsWith('K1')&&s.stop.code==='139')cuts.add(s.d+side*475)
    if(key==='Kc'&&s.stop.name==='용산')cuts.add(s.d-dir*(side===1?965:185))
  }
  for(const {a,z} of railDecks(c)){cuts.add(a);cuts.add(z)}
  for(const span of [...water,guil,fork])if(span){cuts.add(span.a);cuts.add(span.b)}
  const sorted=[...cuts].filter(d=>d>=0&&d<=c.length).sort((a,b)=>a-b)
  const kinds={},tags={},issues=[],unsupported=[]
  let samples=0,peak=0,looseBank=0,loosePier=0,blockedPier=0
  const note=(kind,d,gap)=>{
    const p=c.frame(d),station=c.nearest(d)
    return {kind,d:round(d),gap:round(gap),station:station.stop.name,offset:round(d-station.d),
      rail:round(p.y),ground:round(land.ground(p.x,p.z)),lat:+(37.566-p.z/110990).toFixed(6),
      lon:+(126.978+p.x/88400).toFixed(6),way:osm?.(p)?.way}
  }
  for(let i=1;i<sorted.length;i++){
    const a=sorted[i-1],z=sorted[i],mid=(a+z)/2
    if(z-a<=.0001||(c.track.zones.findLast(([d])=>d<=mid)??c.track.zones[0])[1]===1)continue
    const s=c.nearest(mid)
    let kind
    if(onHan(c,mid))kind='han'
    else if(water.some(b=>mid>=b.a&&mid<b.b)||
      key==='Kc'&&s.stop.code==='K129'&&(mid-s.d)*dir>=310&&(mid-s.d)*dir<=1466)kind='river'
    else if(mid>=platformEnd(c,s,-1)&&mid<platformEnd(c,s,1))kind='platform'
    else if(guroLayout(c,mid)||oryuSection(c,mid)||hanLayout(c,mid)||
      [fork,guil].some(r=>r&&mid>=r.a&&mid<r.b)||turn!==undefined&&(mid-turn)*dir>=0||
      hall&&mid>=hall.start&&mid<hall.end||
      key.startsWith('K1')&&s.stop.code==='139'&&Math.abs(mid-s.d)<475||
      key==='Kc'&&s.stop.name==='용산'&&(mid-s.d)*dir>=-965&&(mid-s.d)*dir< -185)kind='yard'
    else{
      probe.banks=[]
      probe.frames.clear()
      if(key==='K8'&&s.stop.code==='821')namwiryeApproach(probe,a,z,s)
      else viaduct(probe,a,z)
      if(yongsanNorthAxes(c,mid))yongsanNorthYard(probe,a,z)
      kind='track'
    }
    for(let d=2+4*Math.ceil((a-2)/4);d<z;d+=4){
      samples++
      // The AREX retaining wall can end part way through a streaming cell.
      const gap=kind==='track'?Math.max(...probe.banks.map(foot=>foot(d,land))):-Infinity
      const support=kind==='track'?(gap===-Infinity?'deck':'bank'):kind
      kinds[support]=(kinds[support]??0)+1
      const p=c.frame(d),depth=p.y-land.ground(p.x,p.z)
      peak=Math.max(peak,depth)
      if(osm){
        const id=support+'/'+(osm(p)?.tag??'unknown')
        tags[id]=(tags[id]??0)+1
      }
      if(support==='bank'){
        if(gap>.05){looseBank++;issues.push(note('bank',d,gap))}
      }else if(support==='deck'&&depth>1.6)unsupported.push(d)
    }
  }
  const piers=[],pierTags={},unconfirmedPiers=[]
  for(const {d,x,y,w,l} of probe.piers){
    const pt=probe.coord(d,x,y),p=c.frame(d)
    // Include the corners, using the same road and yard source segments
    // regardless of which nearby tiles would currently be rendered.
    if(!land.railPierClear(pt.x,pt.z,Math.hypot(w,l)/2)){
      blockedPier++
      issues.push(note('pierOverlap',d,p.y-land.ground(pt.x,pt.z)))
    }
    // Check the rail carried by the pier. A portal column may itself sit
    // by a different road. Endpoint projection can put a single 4 m deck
    // sample across the tag boundary with no pier on the adjoining bank.
    if(osm){
      const tag=osm(p)?.tag??'unknown'
      pierTags[tag]=(pierTags[tag]??0)+1
      if(tag!=='bridge'&&unconfirmedPiers.length<8)unconfirmedPiers.push(note('pier/'+tag,d,p.y-land.ground(p.x,p.z)))
    }
    let gap=pt.y-land.ground(pt.x,pt.z)
    for(const q of [-w/2,w/2])for(const t of [-l/2,l/2])
      gap=Math.max(gap,pt.y-land.ground(pt.x-p.dz*q+p.dx*t,pt.z+p.dx*q+p.dz*t))
    if(gap>.05){loosePier++;issues.push(note('pier',d,gap))}
    else piers.push(d)
  }
  // Flag long gaps only. The ordinary spans are about 27 m. A road can
  // displace a pier, and the platform hall or abutment may support an end.
  let first,last,open=0
  const flush=()=>{
    if(first!==undefined&&last-first>=64){open++;issues.push(note('unsupported',(first+last)/2,last-first+4))}
    first=last=undefined
  }
  piers.sort((a,b)=>a-b)
  let j=0
  for(const d of unsupported){
    while(j<piers.length&&piers[j]<d-2)j++
    if(piers[j]<=d+2){flush();continue}
    if(last!==d-4){flush();first=d}
    last=d
  }
  flush()
  return {key,dir,type:booking?.run[1]??'free',train:booking?.run[0],samples,kinds,tags:osm?tags:undefined,
    pierTags:osm?pierTags:undefined,unconfirmedPiers:osm?unconfirmedPiers:undefined,
    peak:round(peak),piers:probe.piers.length,looseBank,loosePier,blockedPier,open,
    examples:issues.sort((a,b)=>b.gap-a.gap).slice(0,8)}
}
const totals={courses:0,samples:0,piers:0,looseBank:0,loosePier:0,blockedPier:0,open:0}
for(const trip of journeys()){
  const row=audit(trip)
  console.log(JSON.stringify(row))
  totals.courses++
  for(const k of ['samples','piers','looseBank','loosePier','blockedPier','open'])totals[k]+=row[k]
}
console.error(JSON.stringify(totals))
if(totals.looseBank||totals.loosePier||totals.blockedPier||totals.open)process.exitCode=1
