import {coveredCheongdam,onTruss,spans} from '../../../../src/scene/bridges.ts'
import {trip} from '../../fixture.mjs'
const routes=[['K1',0,1],['K1',-1,-1],['K2',0,1],['K3',0,1],['K4',-1,-1],['K7',0,1],['K7',-1,-1],['Kc',0,1],['Ke',-1,-1],['Kf',0,1]]
export default Object.fromEntries(routes.map(([route,from,dir])=>[route+(dir>0?'+':'-'),async()=>{
  const {course:c,input}=await trip(route,from,dir),inside=[]
  for(let d=0;d<c.length;d+=c.length/900)inside.push(coveredCheongdam(c,d),onTruss(c,d))
  return {input,output:{spans:spans(c).map(s=>[s.a,s.b,s.mid]),truss:spans(c).map(s=>s.truss),inside}}
}]))
