// 상가·좌판 사례가 함께 쓰는 땅, 묶음과 캔버스 기록.
import {Batch} from '../../../../src/scene/geometry.ts'
import {Surfaces} from '../../../../src/scene/materials.ts'
import {reader} from '../../../../native/metal/js/host/canvas.js'

/** 완만한 비탈이 100 m와 70 m마다 끊긴다. 끊긴 자리에서는 점포가 빠져야 한다. */
export const land={ground:(x,z)=>20+.02*(x%100)+.015*(z%70),water:()=>false,onTrack:()=>false,plantingClear:()=>true}
export const batch=()=>new Batch({line:{code:'K2'},layoutSign:()=>1},new Surfaces())
/** 캔버스에 쌓인 명령. Rust 쪽은 seoul-canvas의 trace로 비교한다. */
export function ops(texture){
  let seen
  reader(d=>(seen=d,new Uint8Array(4)))(texture.image,0,0,1,1)
  return JSON.stringify(JSON.parse(seen)[0].ops)
}
/** 장면에 더한 메시의 이름을 재질 이름으로도 쓴다. */
export function finished(b){
  for(const o of b.group.children)o.material.name||=o.name
  return {draws:b.group,materials:[...new Set(b.group.children.map(o=>o.material))]}
}
