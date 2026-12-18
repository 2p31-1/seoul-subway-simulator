// 선로 모듈이 직접 만드는 재질: 자갈, 본선 자갈, 둑, 방음판, 투명 방음판, 풀잎.
import {ballast} from '../../../../src/scene/ballast.ts'
import {bankSurface} from '../../../../src/scene/rail-ground.ts'
import {trackSection} from '../../../../src/scene/way.ts'
import {barriers} from '../../../../src/scene/verge.ts'
import {surfaces,trip} from '../../fixture.mjs'
export default {materials:async()=>{
  const kit=await surfaces(),{course:c,input}=await trip('K4')
  ballast(kit);bankSurface({kit})
  const walls=barriers(c,0,c.length)
  // 방음벽이 있는 칸을 모두 만들면 방음판과 투명판이 생긴다.
  const cells=[...new Set(walls.map(w=>Math.floor((w.a+w.z)/120)))]
  for(const k of cells)trackSection(c,kit,k*60,(k+1)*60)
  const keys=['ballast','track-ballast','rail-bank','absorber','acrylic','blade'].filter(k=>kit.has(k))
  return {input:{...input,cells,keys},output:{walls:walls.map(w=>[w.a,w.z,w.first,w.last]),
    materials:keys.flatMap(k=>[kit.material(k),kit.material(k,true)])}}
}}
