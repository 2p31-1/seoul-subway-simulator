// 모든 계통·방향의 선로변 배치.
import {controlAt,waysidePlan} from '../../../../src/scene/waysidePlan.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {trip} from '../../fixture.mjs'
const pairs=[['K1','124','125'],['K1S','133','134'],['K1','100-3','100-2'],['K2D','234','234-1'],['K4','442','443'],['K4','443','444'],['Kd','K251','K252'],['Kd','K244','K245'],
  ['Ki','S15','S16'],['Kb','D01','D02'],['Kl','S110','S111'],['K3','',''],['K1G','P144-1','P142']]
export default {
  control:()=>({input:pairs,output:pairs.map(p=>controlAt(...p))}),
  ...Object.fromEntries(Object.keys(routes).flatMap(r=>[1,-1].map(dir=>[r+(dir>0?'+':'-'),async()=>{
    const {course,input}=await trip(r,dir>0?0:-1,dir)
    return {input,output:waysidePlan(course).map(s=>s.kind==='signal'?{...s.signal,kind:'signal'}:s)}
  }])))
}
