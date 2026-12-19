import {hanLayout,hanSiding,onHan,yongsanAprons} from '../../../../src/scene/han.ts'
import {trip} from '../../fixture.mjs'
const routes=[['K1',0,1],['K1',-1,-1],['K1S',0,1],['K1S',-1,-1]]
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),h=c.track.han,at=[],layout=[]
  for(let d=Math.min(h.yongsan,h.noryangjin)-900;d<Math.max(h.yongsan,h.noryangjin)+900;d+=6.7){
    const l=hanLayout(c,d)
    at.push(d);layout.push([onHan(c,d),l?[l.pair,l.gap,l.y,...l.positions]:null,hanSiding(c,d)])
  }
  return {input:{...input,at},output:{layout,aprons:yongsanAprons(c,c.stations.find(s=>s.stop.name==='용산')).map(a=>[a.left,a.right,a.fence])}}
}]))
