import type {Course,Platform} from '../course.ts'
import type {Apron} from './openStation.ts'

// Hankuk University of Foreign Studies began as one island. Platform 1 was
// added outside the road for Sinimun, and that face of the island was closed
// with a railing (#26741, #18611, #790). Trains for Hoegi still use the other
// face (#4482). OSM draws the two roads 8.5 m apart along the platforms.
const plans:Record<string,{pitch:number,outer:number}>={'122':{pitch:8.5,outer:5.8}}
export const splitSide=(line:string,code:string)=>line.startsWith('K1')?plans[code]:undefined

export function splitAprons(c:Course,st:Platform):Apron[]|undefined{
  const plan=splitSide(c.line.code,st.stop.code)
  if(!plan||st.absent)return
  const e=st.edge,gap=plan.pitch
  return st.side>0?
    [{left:e,right:gap-e,fence:1},{left:gap+e,right:gap+e+plan.outer,fence:1}]:
    [{left:-e-plan.outer,right:-e,fence:-1},{left:e,right:gap-e,fence:-1}]
}
/** The closed face of the island, not the outer edge of the other platform. */
export const closedFace=(line:string,code:string,x:number)=>{
  const plan=splitSide(line,code)
  return !!plan&&x>0&&x<plan.pitch
}
