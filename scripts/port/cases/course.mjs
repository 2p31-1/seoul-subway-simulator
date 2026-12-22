import {trip} from '../fixture.mjs'
import {sharedRoute,spacing} from '../../../src/seoul/track-spacing.ts'
const routes=[['K1',0,1],['K1',-1,-1],['K2',0,1],['K2','신촌',-1],['K2','당산',1],['K2','당산',-1],['K2','성수',1],['K2','성수',-1],['K2','한양대',1],['K2','건대입구',-1],['K3',0,1],['K4',0,1],['K4',-1,-1],['K5',0,1],['K7',0,1],['K9',0,1],['Kc',0,1],['Ke',-1,-1],['Kj',0,1],['Kp',0,1]]
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+from+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir)
  const frames=[],values=[]
  for(let d=-480.3;d<c.length+480;d+=c.length/1500){
    const p=c.frame(d);frames.push(p.x,p.y,p.z,p.dx,p.dz,p.yaw,p.pitch,p.roll)
    values.push(c.limit(d),+c.tunnel(d),c.suggested(d),c.curvature(d),c.grade(d),c.layoutSign(d))
  }
  const along=[]
  for(let d=1;d<c.length;d+=c.length/400){
    const k=c.coach(d)
    along.push(c.surfaceLevel(d),c.chainage(d),spacing(c,d),+sharedRoute(c,d,3),c.nearest(d).index,k.x,k.yaw,k.pitch,k.roll,c.bodyEdge(d,4,1))
  }
  return {input,output:{length:c.length,frames:Float64Array.from(frames),values:Float64Array.from(values),along:Float64Array.from(along),
    stations:c.stations.map(s=>[s.d,s.half,s.index,s.outside,s.edge,s.stop.name])}}
}]))
