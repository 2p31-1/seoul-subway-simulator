// gyeongwon-road.ts: 경원선을 넘는 도로의 보정과 서빙고 지하차도의 지형.
import {gyeongwonOverpass,gyeongwonRoads,oksuApproachRoads,seobinggoRoadCut} from '../../../../src/scene/gyeongwon-road.ts'
import {streets} from './roads.mjs'
import {course} from './lines.mjs'
const pick=r=>[r[0],r[1],r[2],r[3],r[4],r[5]?1:0,r[6]??0,r[7]??0,r[8]?1:0,r[9]??0,r[10]??0,r[11]??0,r[12]??0,r[13]??0,r[14]??0,r[15]??0]
const range=(a,b)=>Array.from({length:b-a+1},(_,i)=>a+i)
const cells=range(-7,22).flatMap(i=>range(0,22).map(j=>[i,j]))
const rows=roads=>cells.map(([i,j])=>(roads[i+','+j]??[]).map(pick))
export default {
  async roads(){
    const {c,input}=course('Kc',1),all=await streets(),out=gyeongwonRoads(all),nodes=new Map()
    seobinggoRoadCut(nodes)
    return {input,output:{rows:rows(out),overpass:cells.map(([i,j])=>(out[i+','+j]??[]).map(r=>gyeongwonOverpass(c,r))),
      nodes:[...nodes].map(([k,n])=>[k,n.range,n.x,n.y,n.inside]).sort((a,b)=>a[0]-b[0])}}
  },
  async oksu(){
    const {c,input}=course('K3',1),out=oksuApproachRoads(await streets())
    return {input,output:{rows:rows(out),overpass:cells.map(([i,j])=>(out[i+','+j]??[]).map(r=>gyeongwonOverpass(c,r)))}}
  }
}
