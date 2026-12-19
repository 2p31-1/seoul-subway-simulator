// 서부 역이 직접 그리는 안내판. 역 하나를 그리며 처음 만드는 재질 이름마다 한 장씩 기록한다.
import * as T from 'three'
import {Batch} from '../../../src/scene/geometry.ts'
import {guilStation} from '../../../src/scene/guil.ts'
import {gwangmyeongStation} from '../../../src/scene/gwangmyeong.ts'
import {yeongdeungpoStation} from '../../../src/scene/yeongdeungpo.ts'
import {trip} from '../fixture.mjs'
const plain=new T.MeshStandardMaterial()
const labels={ads:['','','',''],nameFor:()=>''}
export default async({capture})=>{
  const stations=[['K1','구일',(b,st,f)=>guilStation(b,st,labels,f)],['K1G','광명',(b,st,f)=>gwangmyeongStation(b,st,[],labels,f,0,()=>{})],
    ['K1','영등포',(b,st,f)=>yeongdeungpoStation(b,st,[],labels,f,0,()=>{})]]
  for(const [route,name,draw] of stations){
    const {course:c}=await trip(route,0,1),st=c.stations.find(s=>s.stop.name===name)
    const run=has=>draw(new Batch(c,{has,sign(){},set(){},ownSign(){},material:()=>plain}),st,c.line.train.floor-.026)
    const keys=new Set();run(key=>{keys.add(key);return true})
    for(const key of keys){let made=false;capture(key,()=>run(k=>k!==key||made||!(made=true)))}
  }
}
