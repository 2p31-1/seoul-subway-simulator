// yongsan-roof.ts: 두 길이의 지붕을 양방향으로 그린다.
import {yongsanRoof} from '../../../../src/scene/yongsan-roof.ts'
import {course,drawn} from './west.mjs'
const list={}
for(const [key,end] of [['K1',177.8],['Kc',134]])for(const dir of [1,-1])list[key+dir]=()=>{
  const {c,input}=course(key,dir),d=c.stations.find(s=>s.stop.name==='용산').d
  return {input:{...input,args:[d,16.37,end]},output:drawn(c,b=>yongsanRoof(b,d,16.37,end))}
}
export default list
