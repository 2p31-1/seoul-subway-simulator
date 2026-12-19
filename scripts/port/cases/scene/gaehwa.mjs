// gaehwa.ts: 개화역과 차량기지. 나무는 잎 재질이 있을 때만 심는다.
import {MeshStandardMaterial} from 'three'
import {gapAt} from '../../../../src/scene/way.ts'
import {gaehwa} from '../../../../src/scene/gaehwa.ts'
import {material} from '../../encode.mjs'
import {bench,course,drawn,kit,labels,station} from './west.mjs'
const list={}
// 잎 재질은 공용 재질표에 늘 있다. 나무가 없는 사례에서는 없는 것처럼 답한다.
const has=kit.has.bind(kit)
// 그림자를 드리우는지는 재질 종류가 정하므로 Rust 시험과 같은 종류로 둔다.
kit.set('Seoul foliage',new MeshStandardMaterial())
for(const trees of [false,true])for(const dir of [1,-1])list['K9'+dir+(trees?' 나무':'')]=async()=>{
  kit.has=k=>(trees||k!=='Seoul foliage')&&has(k)
  const {c,input}=course('K9',dir),st=station(c,'901'),f=c.line.train.floor-.026,gap=gapAt(c,st.d)
  const output=drawn(c,b=>gaehwa(b,st,gap,f,labels,bench(b)))
  kit.has=has
  // 잔디 그림은 늦게 온다.
  while(!kit.material('depot grass').map.image)await new Promise(r=>setTimeout(r,1))
  return {input:{...input,f,gap,trees},output:[output,['depot grass','depot ballast'].map(k=>material(kit.material(k)))]}
}
export default list
