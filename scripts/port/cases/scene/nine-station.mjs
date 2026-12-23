// 9호선 지하 승강장의 벽, 천장, 계단, 기둥과 안내판. 승강장 배치는 웹의 Station에서 얻는다.
import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Station} from '../../../../src/scene/station.ts'
import {nineConcourse,nineStation} from '../../../../src/scene/nine-station.ts'
import {signs} from '../../../../src/scene/signs.ts'
import {trip,network,surfaces} from '../../fixture.mjs'
// 상대식 1~3단계, 급행과 일반이 나뉜 섬, 전용 표지가 있는 역.
const stops=['903','905','910','915','917','920','925','926','929','931','935','938']
// 정방향은 계단이 대합실로 이어진 모습, 역방향은 덮개 아래에서 끝나는 모습.
const run=(route,code,dir)=>async()=>{
  const {course:c,input}=await trip(route,0,dir),net=await network(),kit=await surfaces()
  const st=c.stations.find(s=>s.stop.code===code)
  const {aprons,a,z}=new Station(c,kit,st,net,new T.Scene())
  const labels=signs(kit,c,st,net)
  const f=c.line.train.floor-.026,wall=Math.min(...aprons.map(p=>p.left))-.13,far=Math.max(...aprons.map(p=>p.right))+.21
  const at=[a,z,f,f+4.07,wall,far],b=new Batch(c,kit)
  // 벽 쪽 선반은 승강장 끝과 벽이 같을 때만 생긴다.
  if(aprons[0].fence!==0){at[4]=aprons[0].left;at[5]=aprons.at(-1).right}
  const above=dir>0,[,,floor,ceiling,...sides]=at
  nineStation(b,st,aprons,labels,...at,above?nineConcourse(st,aprons,floor,ceiling,...sides):undefined)
  return {input:{...input,station:st.index,aprons:aprons.map(p=>[p.left,p.right,p.fence]),at,above},output:b.finish().group}
}
export default Object.fromEntries([['K9',1],['K9',-1],['K9X',1]].flatMap(([route,dir])=>
  stops.filter(code=>route==='K9'||['905','915','920'].includes(code)).map(code=>[route+' '+code+' '+dir,run(route,code,dir)])))
