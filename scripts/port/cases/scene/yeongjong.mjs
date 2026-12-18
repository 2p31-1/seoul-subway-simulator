// yeongjong.ts: 영종대교 전 구간.
import {yeongjongBridge,yeongjongSpan} from '../../../../src/scene/yeongjong.ts'
import {both,chunks,course} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Ke',dir),s=yeongjongSpan(c)
  return {input,output:{span:[s.a,s.b,s.start],bridge:chunks(c,s.a,s.b,240,(b,a,z)=>yeongjongBridge(b,a,Math.min(z,s.b),s))}}
})
