// 종점 정차 표지. 모든 노선의 양 끝을 60 m 칸으로 나눠 만들고, 번호판의 그림도 낸다. Rust 쪽은 scene/terminal_markers.rs의 시험이다.
import {Batch} from '../../../../src/scene/geometry.ts'
import {terminalMarkers} from '../../../../src/scene/terminal-markers.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {trip,surfaces} from '../../fixture.mjs'
const run=(route,dir)=>async()=>{
  const {course,input}=await trip(route,dir>0?0:-1,dir),kit=await surfaces(),front=course.stations.at(-1).d+course.halfTrain
  // 칸의 경계가 표지 사이에 오는 경우도 하나 넣는다.
  const spans=[...[-2,-1,0].map(i=>{const a=(Math.floor(front/60)+i+1)*60;return [a,a+60]}),[front-5,front],[front,front+7.8]]
  const models=spans.map(([a,z])=>{const b=new Batch(course,kit);terminalMarkers(b,a,z);return b.finish().group})
  const key='terminal-cars-'+course.line.train.count,plate=kit.has(key)?kit.material(key).map.image:undefined
  return {input:{...input,spans,plate:plate?JSON.stringify(plate.recorder.log):null},output:{models,plate:!!plate}}
}
export default Object.fromEntries(Object.keys(routes).flatMap(r=>[1,-1].map(d=>[r+(d>0?'+':'-'),run(r,d)])))
