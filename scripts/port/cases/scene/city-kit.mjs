// 상가·좌판 사례가 함께 쓰는 땅, 묶음과 캔버스 기록.
import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {surfaces} from '../../fixture.mjs'
import {reader} from '../../../../native/metal/js/host/canvas.js'

/** 완만한 비탈이 100 m와 70 m마다 끊긴다. 끊긴 자리에서는 점포가 빠져야 한다. */
export const land={ground:(x,z)=>20+.02*(x%100)+.015*(z%70),water:()=>false,onTrack:()=>false,plantingClear:()=>true}
const course={line:{code:'K2'},layoutSign:()=>1,frame:()=>({x:0,y:0,z:0,dx:0,dz:1,yaw:0,pitch:0,roll:0})}
let kit=await surfaces()
// 선로를 따라 놓은 것이 하나라도 있으면 회전 순서가 YXZ로 남는다. 앱에서는 늘 그렇다.
new Batch(course,kit).place(new T.BoxGeometry(),'base',0,0,0,1,1,1)
export const batch=()=>new Batch(course,kit)
/** 앞 사례가 만든 재질을 쓰지 않게 한다. */
export const renew=async()=>{kit=await surfaces()}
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
