// gyeonggang.ts: 경강선 역마다 지붕, 역사, 하부 공간.
import {MeshBasicMaterial} from 'three'
import {gyeonggangStation,hallHeight} from '../../../../src/scene/gyeonggang.ts'
import {gapAt} from '../../../../src/scene/way.ts'
import {both,course,drawn,floor,kit,labels as shared,sides} from './lines.mjs'
// 출입구 판과 역명 기둥. 앱의 시험용 간판에는 이미 있다.
const labels={...shared,entrance:'sign-entrance',pylon:'sign-pylon'}
for(const key of [labels.entrance,labels.pylon])if(!kit.has?.(key))kit.set(key,new MeshBasicMaterial())
export default both(dir=>{
  const {c,input}=course('Kh',dir),f=floor(c)
  // 홀수 번째 역에는 난간 없는 섬식 승강장 하나를 준다. 상대식인 신둔은 뺀다.
  const aprons=st=>st.index%2&&st.stop.code!=='K416'?[{left:st.edge,right:gapAt(c,st.d)-st.edge,fence:0}]:sides(c,st)
  return {input,output:{height:c.stations.map(s=>[-41,-37,0,35.9,36].map(t=>hallHeight(s,s.d+t))),
    halls:c.stations.filter(s=>s.outside).map(st=>drawn(c,b=>gyeonggangStation(b,st,aprons(st),labels,st.d-st.half,st.d+st.half,f)))}}
})
