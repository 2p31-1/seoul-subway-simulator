// 본선에서 갈라지는 분기기의 위치. 지도의 측선은 지형이 필요해 scene/seoul-land-line에서 함께 견준다.
import {turnoutsBetween} from '../../../../src/seoul/turnouts.ts'
import {trip} from '../../fixture.mjs'
import {junction} from '../scene/seongsu-roads.mjs'
const routes=['K1','K1S','K1D','K1G','K2','K2S','K3','K4','K5','K6','K7','K8','K9','K9X','Ka','Kb','Kc','KcS','KcN','KcD','Kd','Ke','Kf','KfG','Kg','Kh','Ki','Kj','Kk','Kl','Km','Kn','Ko','Kp']
const cases={}
for(const route of routes)for(const dir of [1,-1])cases[route+(dir>0?'':' reverse')]=async()=>{
  const {course:c,input}=await trip(route,dir>0?0:-1,dir),roads=await junction(route)
  return {input:roads?{...input,roads}:input,output:Float64Array.from(turnoutsBetween(c,0,c.length).flatMap(t=>[t.toe,t.frog,t.side,t.turn,t.number]))}
}
export default cases
