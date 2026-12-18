// gyeongwon-river.ts: 경원선 건널목, 움직이는 차단기, 강변의 나무와 건물.
import {InstancedMesh} from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {crossingPose,gyeongwonCuts,gyeongwonCrossings,gyeongwonRiver,gyeongwonShoulder,updateGyeongwonCrossings} from '../../../../src/scene/gyeongwon-river.ts'
import {both,chunks,course,kit,station} from './lines.mjs'
const list=both(dir=>{
  const {c,input}=course('Kc',dir),a=station(c,'K110').d,z=station(c,'K116').d
  const sites=gyeongwonCrossings(c)
  return {input,output:{cuts:gyeongwonCuts(c),
    river:chunks(c,a-60,z+60,240,(b,a,z)=>gyeongwonRiver(b,a,z)),
    shoulder:sites.map(s=>[-1,1].map(side=>chunks(c,s.d-30,s.d+30,60,(b,a,z)=>gyeongwonShoulder(b,a,z,side,d=>side*2+d*1e-5)))),
    pose:[-400,-120,-70,0,60,150,240,300,400].flatMap(d=>[0,.3,1.1].map(t=>{const p=crossingPose(d,100,t);return [p.angle,p.blink]})),
    motion:sites.map(s=>{
      const b=new Batch(c,kit,'');gyeongwonRiver(b,s.d-30,s.d+30);b.finish()
      return [-400,-250,-210,-190,0,140,400].map((t,i)=>{
        updateGyeongwonCrossings(b,{position:s.d+t,elapsed:i*.37})
        // 차단봉과 등은 인스턴스 수로 찾는다.
        return b.group.children.filter(m=>m instanceof InstancedMesh&&(m.geometry.type==='CylinderGeometry'&&m.geometry.parameters.radiusTop===.096||
          m.geometry.type==='BoxGeometry'&&m.count<60&&m.material.name==='paint'&&m.boundingSphere.radius>9&&m.geometry.id!==m.parent.children[0].geometry.id))
          .map(m=>[[...m.instanceMatrix.array],[...m.instanceColor.array]])
      })
    })}}
})
list.bare=()=>{
  const {c,input}=course('Kc',1,true),d=station(c,'K112').d
  return {input,output:chunks(c,d-640,d+480,160,(b,a,z)=>gyeongwonRiver(b,a,z))}
}
list.other=()=>{const {c,input}=course('K2',1);return {input,output:gyeongwonCuts(c)}}
export default list
