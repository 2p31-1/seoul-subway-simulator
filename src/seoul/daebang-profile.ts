import type {Track} from '../course.ts'
import type {Dir,Line} from '../lines.ts'

// The Gyeongbu main pair (Seoul expresses and long-distance trains) runs
// west of the four Line 1 tracks as far as Noryangjin and east of them from
// Daebang. OSM ways 313919150/1 (tunnel, layer -1) take it underneath,
// 175 m long. Rail levels are estimates: Daebang has its platforms on the
// second floor, while Singil is a ground-level station below its concourse.
export const underpass={north:[-4338.4,5811.6],south:[-4505.5,5864.6]} as const
export const underpassLevel=19.9
const singilLevel=22.3

export function fitDaebang(line:Line,dir:Dir,stops:Track['stops'],{profile,zones,path}:Pick<Track,'profile'|'zones'|'path'>,main:boolean){
  const at=(code:string)=>stops.find(s=>line.stops[s.i].code===code)
  const noryangjin=at('136'),daebang=at('137'),singil=at('138')
  if(!noryangjin||!daebang||!singil)return
  const level=(d:number)=>profile.find(p=>p[0]===d)!
  level(singil.d)[1]=singilLevel
  if(!main)return
  // Neither station has a platform on this pair.
  daebang.absent=singil.absent=true
  level(daebang.d)[1]=underpassLevel
  const nearest=([x,z]:readonly [number,number])=>{
    let best=Infinity,d=0
    for(const [u,v,s] of path){
      const r=(u-x)**2+(v-z)**2
      if(r<best){best=r;d=s}
    }
    return d
  }
  const north=nearest(underpass.north),south=nearest(underpass.south)
  // Leave the level of the other four tracks beyond the shared Noryangjin
  // yard and be down before the north mouth.
  profile.push([noryangjin.d+dir*460,26.1,0],[north-dir*20,underpassLevel,0])
  profile.sort((a,b)=>a[0]-b[0])
  const a=Math.min(north,south),b=Math.max(north,south)
  const i=zones.findLastIndex(z=>z[0]<a)
  zones.splice(i+1,0,[a,1,line.max],[b,0,zones[i][2]])
}
