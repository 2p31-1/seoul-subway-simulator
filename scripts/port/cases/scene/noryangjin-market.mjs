// noryangjin-market.ts: 노량진 앞뒤 480 m를 60 m 칸으로 그린다.
import {noryangjinMarket} from '../../../../src/scene/noryangjin-market.ts'
import {course,drawn} from './west.mjs'
const list={}
for(const type of ['일반','급행'])for(const dir of [1,-1])list[type+dir]=()=>{
  const {c,input}=course('K1',dir,type),h=c.track.han.noryangjin,spans=[]
  for(let t=-480;t<480;t+=60)spans.push([h+t,h+t+60])
  return {input:{...input,spans},output:spans.map(([a,z])=>drawn(c,b=>noryangjinMarket(b,a,z)))}
}
export default list
