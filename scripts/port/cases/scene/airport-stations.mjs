// airport-stations.ts: 인천공항 1·2터미널역.
import {airportLight,airportStation} from '../../../../src/scene/airport-stations.ts'
import {gapAt} from '../../../../src/scene/way.ts'
import {bench,both,course,drawn,floor,kit,labels,sides,station} from './lines.mjs'
export default both(dir=>{
  const {c,input}=course('Ke',dir),f=floor(c)
  const halls=['A10','A11'].map(code=>{
    const st=station(c,code)
    return drawn(c,b=>airportStation(b,st,sides(c,st),labels,st.d-st.half,st.d+st.half,f,gapAt(c,st.d),bench(b)))
  })
  const light=['day','dusk','night'].map(mode=>{airportLight(kit,mode);return kit.material('arex-skylight').color.toArray()})
  airportLight(kit,'day')
  return {input,output:{halls,light}}
})
