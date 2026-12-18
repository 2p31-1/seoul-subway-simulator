// gyeonggang.ts: 경강선 역마다 지붕, 역사, 하부 공간.
import {gyeonggangStation,hallHeight} from '../../../../src/scene/gyeonggang.ts'
import {both,course,drawn,floor,labels,sides} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Kg',dir),f=floor(c)
  return {input,output:{height:c.stations.map(s=>[-41,-37,0,35.9,36].map(t=>hallHeight(s,s.d+t))),
    halls:c.stations.filter(s=>s.outside).map(st=>drawn(c,b=>gyeonggangStation(b,st,sides(c,st),labels,st.d-st.half,st.d+st.half,f)))}}
})
