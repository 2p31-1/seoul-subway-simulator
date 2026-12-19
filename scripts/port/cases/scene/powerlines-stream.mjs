// 열차를 따라 전봇대와 송전탑 칸이 드나드는 순서와 보임 여부. 칸의 내용은 scene/powerlines-line이 본다.
import * as T from 'three'
import {PowerLines} from '../../../../src/scene/powerlines.ts'
import {trip} from '../../fixture.mjs'
import {junction} from './seongsu-roads.mjs'
const run=(route,from=0,dir=1)=>async()=>{
  const {course:c,input}=await trip(route,from,dir)
  const power=new PowerLines(new T.Scene(),c)
  await power.load()
  power.build=()=>({group:new T.Group(),dispose(){}})
  const steps=[],output=[]
  // 갱신마다 [x, z, 터널 밖, 지형 설정, 칸을 모두 받는가]
  const step=(x,z,active=true,terrain=true,settled=true)=>{
    steps.push(x,z,+active,+terrain,+settled)
    power.update(x,z,active&&terrain)
    if(settled)output.push({cells:Float64Array.from(power.tiles.keys()),shown:[...power.tiles.values()].map(b=>b.group.visible)})
  }
  const at=(d,...rest)=>{const p=c.frame(Math.min(Math.max(d,0),c.length));step(p.x,p.z,...rest)}
  // 첫 갱신이 터널 안인 경우, 밖으로 나온 경우
  at(0,false);at(0)
  // 보통 속도. 터널과 설정 끄기가 칸 경계와 엇갈린다.
  for(let i=1;i<90;i++)at(i*130,i%23<19,i%31<27,i%3===0)
  // 되돌아가기, 멀리 건너뛰기, 감춘 채 옮기고 다시 켜기
  for(let i=20;i--;)at(9000+i*210,true,true,i%2===0)
  for(const t of [.9,.3,.31,.7])at(c.length*t)
  at(c.length*.5,false);at(c.length*.2,false);at(c.length*.2);at(c.length*.2,true,false);at(c.length*.8,true,true)
  const most=Math.max(...output.map(o=>o.cells.length))
  if(!most)throw Error('전력선이 없는 노선 '+route)
  console.error(route,dir,'갱신',output.length,'가장 많은 칸',most)
  return {input:{...input,roads:await junction(route),steps:Float64Array.from(steps)},output}
}
export default {K1:run('K1'),K2:run('K2'),K7:run('K7','청담',-1),Kb:run('Kb'),'Kf reverse':run('Kf',-1,-1)}
