// 측량 보정과 교차로 여백을 여러 칸의 모든 도로로 비교한다.
import {corrected} from '../../../../src/scene/road-grade.ts'
import {markingRange} from '../../../../src/scene/road-junction.ts'
import {streets,cells} from './roads.mjs'
const rows=async()=>{
  const roads=await streets()
  return {roads,list:cells.flatMap(([i,j])=>corrected(roads[i+','+j]??[]))}
}
export default {
  rows:async()=>({input:cells,output:Float64Array.from((await rows()).list.flatMap(r=>[...Array.from({length:22},(_,i)=>r[i]??0),r[24]??0]))}),
  marks:async()=>{const {roads,list}=await rows();return {input:cells,output:Float64Array.from(list.flatMap(r=>{const m=markingRange(roads,r);return [m.from,m.to]}))}},
}
