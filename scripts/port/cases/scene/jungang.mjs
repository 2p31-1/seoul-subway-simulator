// jungang.ts: 북한강 철교와 중앙선·경춘선 고가.
import {jungangBridge,jungangViaduct} from '../../../../src/scene/jungang.ts'
import {railDecks} from '../../../../src/scene/rail-ground.ts'
import {both,chunks,course,drawn} from './lines.mjs'
const list={}
for(const key of ['Kc','Kf'])for(const [name,f] of Object.entries(both(dir=>{
  const {c,input}=course(key,dir),decks=railDecks(c).filter(q=>q.span)
  const st=c.stations.find(s=>s.stop.code==='K129'),at=m=>st.d+c.dir*m,hits=[]
  const span=(u,v)=>drawn(c,b=>hits.push(jungangBridge(b,Math.min(at(u),at(v)),Math.max(at(u),at(v)))))
  const bridges=st?[span(310,1466),span(-900,-350),span(3000,3100)]:[]
  const some=decks.filter((_,i)=>i%Math.ceil(decks.length/6)===0)
  return {input,output:{hits,bridges,
    viaduct:some.flatMap(q=>chunks(c,q.a,Math.min(q.z,q.a+240),60,(b,a,z)=>hits.push(jungangViaduct(b,a,Math.min(z,q.z))))),
    bank:st?drawn(c,b=>hits.push(jungangViaduct(b,at(370)-20,at(370)+20))):null}}
})))list[key+name]=f
export default list
