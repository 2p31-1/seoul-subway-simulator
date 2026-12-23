import type {Course,Track} from '../course.ts'
import type {Dir} from '../lines.ts'
import {mix} from '../lines.ts'
import map from '../../native/metal/src/port/data/rail-map.json' with {type:'json'}

// One map of the rails. A road is a line of points [x, z, rail level] in
// world coordinates, from north to south, and belongs to no service. A
// service lists the roads it runs over, and takes the roads beside it from
// the same place. Made by scripts/seoul/rail-map.mjs, see docs/rail-map.md.
type Road=number[][]
export const roads:Record<string,Road>=map.roads
const grades:Record<string,number[][]>=map.grades
const mouths:Record<string,number>=map.mouths

type XY=[number,number]
type Route={stops:string[][],forward:XY[][],back:XY[][]}
// The shuttle's last leg, on the outside of Geumcheon-gu Office, over the
// crossover south of it, the Gyeongbu main and the Siheung link.
export const mappedRoads=(key:string,dir:Dir)=>key==='K1G'?dir===1?'gwangmyeong-down':'gwangmyeong-up':undefined
/** Replace the legs between two stops by the roads of the map. */
export function overRoads<R extends Route>(key:string,route:R):R{
  const down=mappedRoads(key,1),up=mappedRoads(key,-1)
  if(!down||!up)return route
  const plan=(name:string)=>roads[name].map<XY>(([x,z])=>[x,z])
  const last=route.forward.at(-1)!,first=route.back[0]
  return {...route,
    forward:[...route.forward.slice(0,-1),[last[0],...plan(down),last.at(-1)!]],
    back:[[first[0],...plan(up).reverse(),first.at(-1)!],...route.back.slice(1)]}
}
/** Rail levels along the mapped part of a path. Its grades and its tunnel
 * mouth replace the generic ones between the two stations. */
export function fitRoads(key:string,dir:Dir,{path,profile,zones}:Pick<Track,'path'|'profile'|'zones'>):Track['rails']{
  const name=mappedRoads(key,dir)
  if(!name)return
  const road=roads[name],n=road.length
  const [x,z]=road[dir===1?0:n-1]
  const at=path.findIndex(p=>p[0]===x&&p[1]===z)
  const level=road.map((_,i):[number,number]=>[path[at+i][2],road[dir===1?i:n-1-i][2]])
  const from=level[0][0],to=level[n-1][0]
  // Stations have a length and keep their level.
  for(let i=profile.length-1;i>=0;i--)if(profile[i][0]>from&&profile[i][0]<to&&!profile[i][2])profile.splice(i,1)
  zones.find(([d])=>d>from&&d<to)![0]=level[dir===1?mouths[name]:n-1-mouths[name]][0]
  return {from,to,level}
}

/** The grades of the map, once those of the other legs are bounded. */
export function gradeRoads(key:string,dir:Dir,rails:Track['rails'],profile:Track['profile']){
  if(!rails)return
  const name=mappedRoads(key,dir)!,n=rails.level.length
  for(const [i,y] of grades[name])profile.push([rails.level[dir===1?i:n-1-i][0],y,0])
  profile.sort((a,b)=>a[0]-b[0])
}

const step=2
type Beside={first:number,x:Float64Array,y:Float64Array}
const offsets=new WeakMap<Course,Map<string,Beside>>()
/** A road beside the train: its offset in the layout and its level above the
 * player's rails, on a grid of 2 m between two distances. */
function beside(c:Course,name:string,a:number,z:number):Beside{
  let list=offsets.get(c)
  if(!list)offsets.set(c,list=new Map())
  let known=list.get(name)
  if(known)return known
  const road=c.dir===1?roads[name]:roads[name].toReversed()
  const first=Math.floor(a/step),n=Math.ceil(z/step)-first+1
  const x=new Float64Array(n).fill(NaN),y=new Float64Array(n).fill(NaN)
  let j=1
  for(let i=0;i<n;i++){
    const d=(first+i)*step,p=c.frame(d)
    const along=(q:number[])=>(q[0]-p.x)*p.dx+(q[1]-p.z)*p.dz
    while(j<road.length&&along(road[j])<0)j++
    if(j===road.length)break
    const q=road[j-1],r=road[j],u=along(q),v=along(r)
    if(u>0)continue
    const t=u/(u-v),px=mix(q[0],r[0],t),pz=mix(q[1],r[1],t)
    x[i]=((pz-p.z)*p.dx-(px-p.x)*p.dz)*c.layoutSign(d)
    y[i]=mix(q[2],r[2],t)-p.y
  }
  known={first,x,y}
  list.set(name,known)
  return known
}
const read=(b:Beside,row:Float64Array,d:number)=>{
  const t=d/step-b.first,i=Math.max(0,Math.min(row.length-2,Math.floor(t)))
  return mix(row[i],row[i+1],t-i)
}

export type Section={
  // Distances between which the roads come from the map.
  a:number,z:number
  /** Metres from the platforms of Geumcheon-gu Office, which keep the layout
   * of the station. */
  out(d:number):number
  back:string
  // The roads on the surface: the pair of Line 1 and the Gyeongbu main, on the
  // player's side and opposite.
  local:[string,string],main:[string,string]
}
const sections=new WeakMap<Course,Section|null>()
/** Where the scenery beside the shuttle follows the map. */
export function railSection(c:Course):Section|undefined{
  let known=sections.get(c)
  if(known===undefined){
    const back=mappedRoads(c.line.code,-c.dir as Dir),rails=c.track.rails
    known=null
    if(back&&rails){
      const st=c.stations.find(s=>s.stop.code==='P144')!
      // Both roads begin a few metres past the platforms.
      const end=st.d+c.dir*(st.half+20),far=c.dir===1?rails.to:rails.from
      const pair=(name:string):[string,string]=>c.dir===1?[name+'-down',name+'-up']:[name+'-up',name+'-down']
      known={a:Math.min(end,far),z:Math.max(end,far),out:d=>(d-end)*c.dir,back,local:pair('gyeongbu-local'),main:pair('gyeongbu-main')}
    }
    sections.set(c,known)
  }
  return known??undefined
}
/** Offset of a road of the map at d, or NaN past its end. */
export function roadOffset(c:Course,name:string,d:number){
  const s=railSection(c)
  if(!s)return NaN
  const b=beside(c,name,s.a,s.z)
  return read(b,b.x,d)
}
/** Its rails above the player's. */
export function roadRise(c:Course,name:string,d:number){
  const s=railSection(c)
  if(!s)return NaN
  const b=beside(c,name,s.a,s.z)
  return read(b,b.y,d)
}
