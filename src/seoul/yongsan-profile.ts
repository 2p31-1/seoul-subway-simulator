import type {Track} from '../course.ts'
import type {Point} from '../lines.ts'

// The two Yongsan-line bridges (OSM 308993307/311) cross over the
// Gyeongbu tracks, whose modelled rail level is about 23.3 m here.
// Estimated crest and underground approach, not survey elevations.
// Both inclines include the station flats and eased changes of grade.
export const yongsanCrest=560
export const yongsanHeight=33.35
export const hyochangHeight=11

// The sparse OSM approaches to the two small underpasses (847193799/801)
// converge to ~2.7 m. Shift only these vertices normal to the pair; retain
// the original chainages, portal and high bridge abutments.
const ramp=[
  [-824.2,3388.5,.72],[-810.4,3412,.53],[-804.5,3422.9,.38],[-795.9,3440.5,.2],
  [-823,3395.1,-.72],[-813.1,3413.5,-.53],[-808,3423.9,-.38],[-799.2,3441.9,-.2]
]
export function alignRamp(p:[number,number]|Point){
  if(p[1]<3388||p[1]>3442)return
  for(const [x,z,offset] of ramp)if(p[0]===x&&p[1]===z){
    p[0]+=.87*offset
    p[1]-=.49*offset
    break
  }
}

export function yongsanProfile(profile:Track['profile'],labels:{name:string}[],distances:number[],path?:Point[]){
  const y=labels.findIndex(s=>s.name==='용산')
  const h=labels.findIndex(s=>s.name==='효창공원앞')
  if(y<0||h<0||Math.abs(h-y)!==1)return
  const station=profile.find(p=>p[0]===distances[h])
  if(!station)return
  station[1]=hyochangHeight
  const d=distances[y]+Math.sign(h-y)*yongsanCrest
  profile.splice(profile.findIndex(p=>p[0]>d),0,[d,yongsanHeight,0])
  path?.forEach(alignRamp)
}
