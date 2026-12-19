// namwirye.ts: 남위례역과 앞뒤 지상 구간.
import {namwiryeApproach,namwiryeStation} from '../../../../src/scene/namwirye.ts'
import {gapAt} from '../../../../src/scene/way.ts'
import {bench,both,chunks,course,drawn,floor,labels,sides,station} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('K8',dir),st=station(c,'821'),f=floor(c),aprons=sides(c,st)
  return {input,output:{hall:drawn(c,b=>namwiryeStation(b,st,aprons,labels,f,gapAt(c,st.d),bench(b))),
    track:chunks(c,st.d-660,st.d+660,60,(b,a,z)=>namwiryeApproach(b,a,z,st))}}
})
