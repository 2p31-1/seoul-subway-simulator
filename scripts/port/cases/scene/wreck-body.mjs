// wreck-body.ts: 실제 차체의 외판·유리·인쇄면을 파손 정도와 끊김에 따라 변형한 결과를 기록한다.
import {makeTrain} from '../../../../src/train/index.ts'
import {Crumple,wreckGeometry} from '../../../../src/scene/wreck-body.ts'
import {stop} from '../train/index.mjs'
const damage=[[.55,.31,.42,1,.55,false],[.9,.72,1.02,-1,.9,true],[.08,.24,.03,1,.24,false]]
const cases=(code,vehicle)=>()=>{
  const train=makeTrain(code,'나','0107',[stop('가','1'),stop('나','2')],{vehicle}),count=train.cars.length
  const list=[...train.fixtures(1),...train.fixtures(count-1)].flatMap(({node,turned})=>node.children.filter(m=>m.isMesh).map(m=>[m,turned]))
  const meshes=list.map(([m,turned])=>{
    const a=m.geometry.attributes
    return {position:a.position.array,normal:a.normal.array,color:a.color.array,finish:a.railFinish.array,slide:a.railSlide.array,uv:a.uv.array,
      index:m.geometry.index.array,turned,glass:m.name.endsWith('/ glass')}
  })
  const output=[]
  damage.forEach(([front,rear,short,side,force,torn],car)=>{
    const crumple=new Crumple(train,{front,rear,short,side,force},car,torn)
    for(const part of torn?['front','rear']:['whole'])for(const [m,turned] of list){
      const g=wreckGeometry(m.geometry,crumple,train,part,turned,m.name.endsWith('/ glass'))
      if(!g){output.push(null);continue}
      const a=g.attributes,rest=[]
      for(let i=0;i<a.position.count;i++)for(const [v,n] of [[a.normal,3],[a.color,3],[a.railFinish,4],[a.railSlide,2]])
        for(let k=0;k<n;k++)rest.push(v.array[i*n+k])
      output.push({position:a.position.array,uv:a.uv.array,rest:Float64Array.from(rest),index:Int32Array.from(g.index.array),
        sphere:Float64Array.of(...g.boundingSphere.center,g.boundingSphere.radius)})
    }
  })
  return {input:{shape:[train.length,train.width,train.height],damage:damage.map(([front,rear,short,side,force,torn])=>({values:[front,rear,short,side,force],torn})),meshes},output}
}
export default {korail:cases('K1','312025'),metro:cases('K2'),five:cases('K5')}
