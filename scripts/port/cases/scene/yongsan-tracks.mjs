import {yongsanTracks} from '../../../../src/scene/yongsan-tracks.ts'
import {trip} from '../../fixture.mjs'
const routes=[['K1',0,1],['K1',-1,-1],['Kc',0,1],['Kc',-1,-1],['K3',0,1]]
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),hub=yongsanTracks(c)
  const values=t=>{const out=[];for(let s=-2000;s<0;s+=3.1){const p=t.point(s);out.push(p.s,p.x,p.y,p.z,p.dx,p.dz,p.yaw,p.pitch)}
    return [t.start,t.end,t.bridgeStart,t.bridgeEnd,t.points.length,Float64Array.from(out)]}
  return {input,output:hub?{hub:[hub.yongsan,hub.from,hub.to],tracks:[hub.ktx,hub.spur,hub.down,hub.up,hub.oneDown,hub.oneUp].map(values)}:null}
}]))
