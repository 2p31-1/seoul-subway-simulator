// gaehwa.ts: 개화역과 차량기지. 나무는 잎 재질이 있을 때만 심는다.
import {gapAt} from '../../../../src/scene/way.ts'
import {gaehwa} from '../../../../src/scene/gaehwa.ts'
import {material} from '../../encode.mjs'
import {bench,course,drawn,kit,labels,station} from './west.mjs'
const list={}
for(const dir of [1,-1])list['K9'+dir]=async()=>{
  const {c,input}=course('K9',dir),st=station(c,'901'),f=c.line.train.floor-.026,gap=gapAt(c,st.d)
  const output=drawn(c,b=>gaehwa(b,st,gap,f,labels,bench(b)))
  // 잔디 그림은 늦게 온다.
  while(!kit.material('depot grass').map.image)await new Promise(r=>setTimeout(r,1))
  return {input:{...input,f,gap},output:[output,['depot grass','depot ballast'].map(k=>material(kit.material(k)))]}
}
export default list
