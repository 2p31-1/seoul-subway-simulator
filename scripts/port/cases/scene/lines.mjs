// 광역·공항 역 사례가 함께 쓰는 재질, 지형, 구간 나누기.
import {MeshBasicMaterial} from 'three'
import {gapAt} from '../../../../src/scene/way.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {bench,course as base,drawn,kit,labels as west,station} from './west.mjs'
export {bench,drawn,kit,station}
// Rust의 Signs::stand_in과 같은 표지를 모두 둔다. 빈 항목이 있으면 그쪽 분기가 시험되지 않는다.
export const labels={...west,wayfinding:[0,1,2,3].map(i=>'sign-wayfinding'+i)}
for(const n of ['liftName','warning','store','mall','towerAd','gangnamGuide','farPole','farPlatform','farExit','waiting','daiso','office',
  'yongsanTransfer','stop','indicator','car','operator'])labels[n]='sign-'+n
for(const key of [...labels.wayfinding,...Object.values(labels)])if(typeof key==='string'&&!kit.has(key))kit.set(key,new MeshBasicMaterial())
for(const key of ['Seoul foliage','Seoul road vehicles'])kit.set(key,new MeshBasicMaterial())
// 높이와 식재 한계를 식으로 둔다. Rust의 gyeongwon_yard 시험 틀에 같은 식이 있다.
export const ground=(x,z)=>14+Math.floor(x/64)%7*.83+Math.floor(z/96)%5*1.17+.001*(x%64)
export const plantingClear=(x,z,w)=>Math.floor((x+w)/37)%5!==0
/** 지형까지 붙인 노선. bare이면 지형 없이 둔다. */
export function course(key,dir,bare=false){
  const out=base(key,dir)
  if(!bare)vergeLand.set(out.c,{ground,plantingClear})
  out.input.bare=bare
  return out
}
/** 양쪽에 하나씩 두는 승강장. */
export const sides=(c,st)=>{
  const gap=gapAt(c,st.d)
  return [{left:-st.edge-4.31,right:-st.edge,fence:-1},{left:gap+st.edge,right:gap+st.edge+4.47,fence:1}]
}
export const floor=c=>c.line.train.floor-.026
/** from부터 to까지 step마다 한 묶음씩 그린다. */
export function chunks(c,from,to,step,draw){
  const out=[]
  for(let a=Math.min(from,to);a<Math.max(from,to)-1e-6;a+=step)out.push(drawn(c,b=>draw(b,a,a+step)))
  return out
}
/** 거리마다 한 값. */
export const sample=(from,to,step,f)=>{const out=[];for(let d=from;d<=to;d+=step)out.push(f(d));return out}
export const both=f=>Object.fromEntries([1,-1].map(dir=>[dir>0?'down':'up',()=>f(dir)]))
