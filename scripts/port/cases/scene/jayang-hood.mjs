// jayang-hood.ts: 자양역 건대입구 쪽 선로를 덮은 방음 터널.
import {drawJayangHood,hoodSupport,jayangHood} from '../../../../src/scene/jayang-hood.ts'
import {both,chunks,course} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('K7',dir),hood=jayangHood(c)
  return {input,output:hood?[[hood.a,hood.z],chunks(c,hood.a-70,hood.z+70,60,(b,a,z)=>{
    drawJayangHood(b,a,z)
    hoodSupport(b,a+30)
  })]:null}
})
