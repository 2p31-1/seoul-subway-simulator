// yeongdeungpo.ts: 영등포역 앞뒤 선로 묶음.
import {yeongdeungpoYard} from '../../../../src/scene/yeongdeungpo.ts'
import {chunks,course,drawn,station} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),st=station(c,'139'),spans=chunks(st.d-480,st.d+480,120)
  return {input:{...input,spans},output:spans.map(([a,z])=>drawn(c,b=>yeongdeungpoYard(b,st,a,z)))}
}
export default list
