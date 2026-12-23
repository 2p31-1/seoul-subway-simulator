import type {Course} from '../course.ts'

// Jangje-ro (OSM 309944035, layer 2) crosses over the airport railway and the
// expressway beside it, about 250 m on the Seoul side of Gyeyang: photos of
// trains leaving the crossover show its deck above the overhead line. The
// railway itself stands on an embankment there, so the bridge rows beside the
// tracks have to be lifted over them.
export function gyeyangOverpass(c:Course,r:number[]){
  if(!c.line.code.startsWith('Ke')||!r[5]||r[4]!==20)return false
  const x=(r[0]+r[2])*.5,z=(r[1]+r[3])*.5
  return x>-21165&&x<-21055&&z>-790&&z<-510
}
