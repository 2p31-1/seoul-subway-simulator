// wreck-effects.ts: 여러 시각의 파편·불꽃·먼지 인스턴스를 그리기 순서대로 기록한다.
import {Vector3} from 'three'
import {Wreck} from '../../../../src/scene/derailment.ts'
import {WreckEffects} from '../../../../src/scene/wreck-effects.ts'
import {country} from './derailment.mjs'
import {trip,surfaces} from '../../fixture.mjs'
const times=[0,.02,.4,1.31,2.7,5.05,9.4,31.2]
const cases=(route,station,offset)=>async()=>{
  const {course:c,input}=await trip(route,station,1),kit=await surfaces(),at=c.stations.find(s=>s.stop.name===station).d+offset
  const runs=[['overspeed',112,1,0],['collision',88,-1,2],['overspeed',38,-1,0]].map(([cause,speed,side,car])=>{
    const q=c.place(at+c.halfTrain,14,6)
    return {cause,speed,side,car,position:at,eye:new Vector3(q.x,q.y,q.z)}
  })
  return {input:{...input,times,runs},output:runs.flatMap(r=>{
    const w=new Wreck(c,{...r,limit:80,elapsed:0,duration:3.6},country(true)),t=c.line.train
    const e=new WreckEffects(kit,w,t.count,t.length,t.width),out=[]
    for(const time of times){
      e.update(time,r.eye,.42)
      for(const mesh of e.group.children){
        const m=mesh.instanceMatrix.array,k=mesh.instanceColor.array,list=new Float32Array(mesh.count*15)
        for(let i=0;i<mesh.count;i++){
          for(let a=0;a<4;a++)for(let b=0;b<3;b++)list[i*15+a*3+b]=m[i*16+a*4+b]
          for(let b=0;b<3;b++)list[i*15+12+b]=k[i*3+b]
        }
        out.push(list)
      }
    }
    return out
  })}
}
export default {open:cases('K1','동두천중앙',500),tunnel:cases('K1','종로3가',300)}
