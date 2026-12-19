import * as T from 'three'
import {FarBridges} from '../../../../src/scene/far-bridges.ts'
import {hanSpans} from '../../../../src/scene/han-crossings.ts'
import {trip} from '../../fixture.mjs'
const modes=['day','dusk','night']
export default {
  material:async()=>{const {course,input}=await trip('K9',0,1),f=new FarBridges(new T.Scene(),course);f.material.name='far-han-bridges';return {input,output:f.material}},
  // 교량마다 가까운 모델과 먼 모델을 세 조명으로 본다.
  models:async()=>{
    const {course}=await trip('K9',0,1),f=new FarBridges(new T.Scene(),course),input=[],output=[]
    f.material.name='far-han-bridges'
    for(const [i,s] of hanSpans.entries())for(const far of [0,1]){
      f.update(s.x+far*2500,s.z,modes[(i+far)%3],true)
      const m=f.group.children.find(m=>m.name===s.name),g=new T.Group()
      m.removeFromParent();g.add(m.clone());input.push([i,far,(i+far)%3]);output.push(g);f.decks.delete(s)
      // 복제하면 겉모습만 남으므로 행렬과 색은 원본 값 그대로인지 함께 확인된다
    }
    return {input,output}
  },
  ...Object.fromEntries([['K1',0,1],['K2',0,1],['K3',-1,-1],['K7',0,1],['Ke',0,1]].map(([route,from,dir])=>[route,async()=>{
    const {course:c,input}=await trip(route,from,dir),f=new FarBridges(new T.Scene(),c),steps=[],output=[]
    for(let k=0;k<300;k++){
      const d=-300+(c.length+600)*(k%150)/150,p=c.frame(d),x=p.x+(k>=150?900*Math.sin(k):0),mode=Math.floor(k/37)%3,visible=k%23!==5
      f.update(x,p.z,modes[mode],visible,k%7?d:undefined);steps.push([d,x,p.z,mode,+visible,k%7?1:0])
      output.push(hanSpans.map(s=>{const m=f.group.children.find(m=>m.name===s.name);return m&&visible&&m.visible?[m.count,m.instanceColor.array[0]]:null}))
    }
    return {input:{...input,steps},output}
  }]))
}
