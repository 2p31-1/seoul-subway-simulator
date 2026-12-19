// gyeongwon-station.ts: 서빙고, 응봉, 왕십리 역사.
import {gyeongwonAccess,gyeongwonHall,gyeongwonStation} from '../../../../src/scene/gyeongwon-station.ts'
import {both,course,drawn,floor,labels,sides,station} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Kc',dir),f=floor(c)
  return {input,output:{access:c.stations.map(s=>gyeongwonAccess(c,s)??null),flags:c.stations.map(s=>gyeongwonStation(c,s)),
    halls:['K112','K115','K116'].map(code=>{const st=station(c,code);return drawn(c,b=>gyeongwonHall(b,st,sides(c,st),labels,f))})}}
})
