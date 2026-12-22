import type {Course} from '../course.ts'
import {slabLine} from './incheon2-track.ts'

// Stretches where one vaulted bore holds both roads. Elsewhere the tunnel is
// a box with a row of piers. Only the order of the sections is taken from the
// front views; the lengths of the boxes are estimates.
//
// Incheon Line 2, both directions (linked from docs/seoul-elevated-platforms
// .md): a horseshoe bore between the stations, a box around the platforms,
// behind the portals and on the whole of the stretches listed here.
const boxed=['I208','I211','I225','I226'],throat=34,mouth=160
// Seohae Line, Ministry of Land front view, Sosa to Wonsi (Ym81vVETkzY). The
// vault begins at the south end of some platforms; a box follows others.
// South of Siheung City Hall and before Wonsi the box is seen to go on.
const vaultAtOnce=['S16','S19','S24','S27'],long=120,usual=60
const spans=new WeakMap<Course,[number,number][]>()

export function twinBores(c:Course){
  let list=spans.get(c)
  if(list)return list
  list=[]
  const seohae=c.line.code==='Ki'
  if(slabLine(c)||seohae)for(let i=0;i<c.stations.length-1;i++){
    const p=c.stations[i],q=c.stations[i+1]
    const [north,south]=p.stop.code<q.stop.code?[p.stop.code,q.stop.code]:[q.stop.code,p.stop.code]
    if(seohae?north<'S16':boxed.includes(north))continue
    const south_=vaultAtOnce.includes(north)?2:long,north_=south==='S28'?long:usual
    const [first,last]=!seohae?[throat,throat]:p.stop.code===north?[south_,north_]:[north_,south_]
    let a=p.d+p.half+first,z=q.d-q.half-last
    // Zones hold the open and covered stretches in turn.
    const open=c.track.zones.filter(([d,covered],k)=>d>p.d&&d<q.d&&c.track.zones[k-1]?.[1]!==covered)
    if(seohae&&open.length)continue
    for(const [d,covered] of open){
      if(covered)a=Math.max(a,d+mouth)
      else z=Math.min(z,d-mouth)
    }
    if(z-a>60&&c.tunnel(a)&&c.tunnel(z)&&c.tunnel((a+z)/2))list.push([a,z])
  }
  spans.set(c,list)
  return list
}
export const inTwinBore=(c:Course,d:number)=>twinBores(c).some(([a,z])=>d>=a&&d<z)
