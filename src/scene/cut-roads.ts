import table from '../../native/metal/src/port/data/cut-roads.json' with {type:'json'}
import type {Course} from '../course.ts'
import type {Roads} from './road-grade.ts'

const narrowed:Record<string,number[][]>=table
// Streets beside a ramp, kept off its retaining walls. Those of no width go. See scripts/seoul/cut-roads.mjs.
export function cutRoads(c:Course,roads:Roads){
  const list=narrowed[c.line.code]
  if(!list)return roads
  // A plain copy: the overlays above this read its own keys.
  const result:Roads={...roads}
  for(const [x,z,u,v,...to] of list){
    const k=Math.floor((x+u)/500)+','+Math.floor((z+v)/500)
    const index=(result[k]??[]).findIndex(r=>r[0]===x&&r[1]===z&&r[2]===u&&r[3]===v)
    if(index<0)continue
    if(result[k]===roads[k])result[k]=result[k].slice()
    if(to[4])result[k][index]=[...to,...result[k][index].slice(5)]
    else result[k].splice(index,1)
  }
  return result
}
