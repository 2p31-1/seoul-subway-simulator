// The rails of a place, once, in absolute coordinates.
//
//   node scripts/seoul/rail-map.mjs <rails.json from rails.py>
//
// Follows the OSM ways of the junction south of Geumcheon-gu Office, bends one
// smooth rail through each road and gives it a level. Writes
//   native/metal/src/port/data/rail-map.json   roads as [x, z, rail level], north to south
// A service names the roads it runs over, see src/seoul/rail-map.ts.
// Plan positions are OSM. Levels are estimates, see docs/rail-map.md.
import {readFileSync,writeFileSync} from 'node:fs'
import {departure} from '../../src/seoul/network.ts'
import {Course} from '../../src/course.ts'
import {fairRails} from '../../src/seoul/rail-curves.ts'

const source=JSON.parse(readFileSync(process.argv[2],'utf8'))
const db=JSON.parse(readFileSync(new URL('../../native/assets/data/seoul.json',import.meta.url),'utf8'))
const ways=new Map(source.ways.map(([id,,nodes])=>[id,nodes.filter(n=>source.nodes[n])]))
const dist=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1])
/** Vertices of consecutive ways, north to south. */
function chain(...ids){
  const out=[]
  for(const id of ids){
    let nodes=ways.get(id)
    if(source.nodes[nodes[0]][1]>source.nodes[nodes.at(-1)][1])nodes=nodes.toReversed()
    for(const n of nodes)if(out.at(-1)!==n)out.push(n)
  }
  return out.map(n=>source.nodes[n])
}
const measure=path=>{let s=0;return path.map((p,i)=>i?s+=dist(p,path[i-1]):0)}
/** Point at a distance along a polyline with its distances. */
function along(path,ds,d){
  let j=1
  while(j<path.length-1&&ds[j]<d)j++
  const t=(d-ds[j-1])/(ds[j]-ds[j-1])
  return path[j].map((v,k)=>path[j-1][k]+t*(v-path[j-1][k]))
}
/** Nearest place of a polyline to a point: distance along it and away. */
function nearest(path,ds,[x,z]){
  let best=Infinity,d=0
  for(let i=1;i<path.length;i++){
    const [a,b]=path[i-1],u=path[i][0]-a,v=path[i][1]-b
    const t=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/(u*u+v*v||1))),r=Math.hypot(a+t*u-x,b+t*v-z)
    if(r<best){best=r;d=ds[i-1]+t*(ds[i]-ds[i-1])}
  }
  return {d,off:best}
}
const step=2
/** One stiff rail through parts of [path, metres it may leave them]. */
function rail(...parts){
  const raw=[],limit=[]
  for(const [path,away] of parts)for(const p of path){
    if(raw.length&&dist(p,raw.at(-1))<.5)continue
    raw.push(p);limit.push(away)
  }
  const ds=measure(raw),n=Math.floor(ds.at(-1)/step)+1
  const x=new Float64Array(n),z=new Float64Array(n),tolerance=new Float64Array(n)
  for(let i=0,j=1;i<n;i++){
    while(j<raw.length-1&&ds[j]<i*step)j++
    const p=along(raw,ds,i*step)
    x[i]=p[0];z[i]=p[1];tolerance[i]=Math.min(limit[j-1],limit[j])
  }
  // The throat of the hall is drawn with corners of 13 degrees and the
  // crossovers as straight chords. Let go of the map quickly there.
  const free=tolerance.map(t=>(t>2?.07:t===.5?.03:.01)*step)
  for(let i=1;i<n;i++)tolerance[i]=Math.min(tolerance[i],tolerance[i-1]+free[i])
  for(let i=n-2;i>=0;i--)tolerance[i]=Math.min(tolerance[i],tolerance[i+1]+free[i])
  fairRails(x,z,tolerance)
  return Array.from(x,(v,i)=>[v,z[i]])
}
/** The inside of a crossover, with a vertex of its own if it has none. */
function chord(way){
  const p=chain(way)
  return p.length>2?p.slice(1,-1):[[(p[0][0]+p[1][0])/2,(p[0][1]+p[1][1])/2]]
}
const between=(path,a,b)=>path.filter(([,z])=>z>=a&&z<=b)

// The commuter pair as Line 1 runs on it.
function commuter(dir){
  const n=db.K1S.stops.length,{plan,tracks}=departure(db,'K1S',dir===1?0:n-1,dir),c=new Course(plan.line,dir,tracks)
  const st=c.stations.find(s=>s.stop.code==='P144'),out=[]
  for(let u=-240;u<=1500;u+=4){const p=c.frame(st.d+dir*u);out.push([p.x,p.z,p.y])}
  return out
}
const localDown=commuter(1),localUp=commuter(-1)
const mainDown=rail([chain(772081521,625513368,625513371),.3]),mainUp=rail([chain(589960561,625513367,625513372),.3])

// Ends of the crossovers and the turnouts into the link. The one for Seoul is
// mapped as a single chord of 111 m between nodes at 12447 and 12548. Its
// blades have to lie further out for a bend that a train can take.
const over={down:[12376.5,12546.9],up:[12430,12568]},fork=12657
const exact=.02
// The two roads of the link are mapped 3.2 m apart where they leave the mains.
// Trains could not pass there. Move both aside for the usual spacing.
function apart(path,other){
  const ds=measure(other)
  return path.map(p=>{
    const {d,off}=nearest(other,ds,p)
    if(off>=4.25||p[1]<fork+60)return p
    const q=along(other,ds,d),k=(4.25-off)/2/off
    return [p[0]+(p[0]-q[0])*k,p[1]+(p[1]-q[1])*k]
  })
}
const linkDown=chain(310013695,310013691),linkUp=chain(310013693,310013692)
const down=rail([between(localDown,12100,over.down[0]),exact],[chord(315014315),.5],
  [between(mainDown,over.down[1],fork),exact],
  [apart(linkDown,linkUp).slice(1),.45],[chain(167718880,876389706).slice(1),2],
  [chain(310013689,625513358).slice(1,-1),4],[chain(1035593119,664258654,783570014,1035593111),.05])
const up=rail([between(localUp,12100,over.up[0]),exact],[chord(315014314),.5],
  [between(mainUp,over.up[1],fork),exact],
  [apart(linkUp,linkDown).slice(1),.45],[chain(167714001,876389705).slice(1),2],
  [chain(347708183,625513360).slice(1,-1),4],[chain(1035593126,783570013,664258639,1035593118),.05])

// Levels. The mains keep that of the commuter pair. The link falls at 30 per
// mille from where it is clear of the main, passes under the Anyangcheon and
// climbs to the hall at Gwangmyeong.
const localAt=measure(localDown),downAt=measure(down)
const surface=p=>along(localDown,localAt,nearest(localDown,localAt,p).d)[2]
const mark=z=>nearest(down,downAt,down.find(p=>p[1]>=z)).d
const start=mark(12768),hall=mark(16380),bend=120,grade=.0294,low=-3,floor=7
const top=surface(along(down,downAt,start))
const bottom=start+(top-low)/grade+bend
function link(p){
  const d=nearest(down,downAt,p).d
  if(d<=start)return surface(p)
  if(d>=hall)return floor
  const u=d-start,run=bottom-start
  if(d<bottom){
    // Parabolas of the same length at either end of the ramp.
    const f=u<bend?u*u/(2*bend):u>run-bend?run-bend-(run-u)**2/(2*bend):u-bend/2
    return top-f*(top-low)/(run-bend)
  }
  const t=(d-bottom)/(hall-bottom),e=.08,h=t<e?t*t/(2*e):t>1-e?1-e-(1-t)**2/(2*e):t-e/2
  return low+(floor-low)*h/(1-e)
}
// Where the straight grades of the link would meet, for the grade posts.
const breaks=[start+bend/2,bottom-bend/2,hall].map((d,i)=>[along(down,downAt,d),[top,low,floor][i]])
const every=(path,metres,level,keep=()=>true)=>path.filter((p,i)=>i%(metres/step)===0||i===path.length-1).filter(keep)
  .map(p=>[+p[0].toFixed(3),+p[1].toFixed(3),+level(p).toFixed(3)])
const near=p=>p[1]>12090&&p[1]<13700
const stop=[db.K1G.forward.at(-1),db.K1G.back[0].toReversed()]
const ridden=(path,[first,last])=>every(path,8,link,p=>p[1]>first[1]+10&&p[1]<last[1]-4)
const ends=stop.map(leg=>[leg[0],leg.at(-1)])
const roads={
  'gyeongbu-local-down':every(localDown.filter(near),2,surface),'gyeongbu-local-up':every(localUp.filter(near),2,surface),
  'gyeongbu-main-down':every(mainDown,8,surface,near),'gyeongbu-main-up':every(mainUp,8,surface,near),
  'gwangmyeong-down':ridden(down,ends[0]),'gwangmyeong-up':ridden(up,ends[1])
}
const grades=Object.fromEntries(['gwangmyeong-down','gwangmyeong-up'].map(name=>[name,breaks.map(([p,y])=>{
  const away=roads[name].map(q=>dist(p,q))
  return [away.indexOf(Math.min(...away)),+y.toFixed(3)]
})]))
// Where the tunnel begins: the north ends of 167718880 and 167714001.
const mouths=Object.fromEntries([['gwangmyeong-down',167718880],['gwangmyeong-up',167714001]].map(([name,way])=>{
  const p=chain(way)[0],away=roads[name].map(q=>dist(p,q))
  return [name,away.indexOf(Math.min(...away))]
}))
writeFileSync(new URL('../../native/metal/src/port/data/rail-map.json',import.meta.url),JSON.stringify({roads,grades,mouths})
  .replaceAll('"gyeongbu','\n"gyeongbu').replaceAll('"gwang','\n"gwang').replace(',"grades"',',\n"grades"').replace(',"mouths"',',\n"mouths"').replace(/}$/,'\n}\n'))

// Report the tightest bend and how far the rail leaves the map.
for(const [name,path,map] of [['down',down,chain(315014315,625513368,310013695,310013691,167718880,876389706,310013689,625513358,1035593119)],
  ['up',up,chain(315014314,625513367,310013693,310013692,167714001,876389705,347708183,625513360,1035593126)]]){
  const ds=measure(path);let tight=[Infinity]
  for(let i=8;i+8<path.length;i++){
    const h=(a,b)=>Math.atan2(b[0]-a[0],b[1]-a[1]),t=Math.abs(h(path[i-8],path[i])-h(path[i],path[i+8]))
    if(8*step/t<tight[0])tight=[8*step/t,...path[i].map(Math.round)]
  }
  const off=map.map(p=>[nearest(path,ds,p).off,...p]).sort((a,b)=>b[0]-a[0])
  console.log(name,Math.round(ds.at(-1)),'m, tightest',Math.round(tight[0]),'m at',tight.slice(1).join(),'| off the map',off.slice(0,4).map(o=>o[0].toFixed(2)+'@'+o[1]+','+o[2]).join(' '))
}
console.log('level at the fork',top.toFixed(1),'mouth',link(down.find(p=>p[1]>=13053)).toFixed(1),'ramp',Math.round(bottom-start),'m')
