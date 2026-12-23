import {Batch} from '../../../src/scene/geometry.ts'
import {gimpoTransfer} from '../../../src/scene/gimpo-transfer.ts'
import {gyeongwonCrossings,gyeongwonRiver} from '../../../src/scene/gyeongwon-river.ts'
import {gyeongwonHall} from '../../../src/scene/gyeongwon-station.ts'
import {incheonTerminal} from '../../../src/scene/incheon-terminal.ts'
import {vergeLand} from '../../../src/scene/verge.ts'
import {trip} from '../fixture.mjs'
// 광역·공항 역이 직접 그리는 표지, 벽화, 담쟁이. 한 묶음에서 그린 순서대로 재질 이름을 함께 준다.
export default async({capture,give})=>{
  const labels=new Proxy({ads:['ad']},{get:(t,k)=>k==='ads'?t.ads:k==='nameFor'?()=>'name':String(k)})
  const pictures=(name,c,run,known=[])=>{
    const keys=[],seen=new Set(['Seoul foliage','creeper',...known])
    const took=key=>{seen.add(key);keys.push(key)}
    const kit={has:key=>seen.has(key),keep:v=>v,sign:took,set:(key,m)=>{seen.add(key);if(m.map?.image?.getContext)keys.push(key)},material:()=>({}),ownSign(){}}
    capture(name,()=>run(new Batch(c,kit,''),()=>new Batch(c,kit,'')))
    give(name,keys)
  }
  const aprons=st=>[{left:-st.edge-4.3,right:-st.edge,fence:-1}]
  const {course:kc}=await trip('Kc')
  vergeLand.set(kc,{ground:()=>14,plantingClear:()=>true})
  const at=code=>kc.stations.find(s=>s.stop.code===code)
  for(const s of gyeongwonCrossings(kc))pictures('crossing '+s.name,kc,b=>gyeongwonRiver(b,s.d-1,s.d+1))
  pictures('verge',kc,b=>{const a=at('K110').d,z=at('K116').d;for(let d=a;d<z;d+=500)gyeongwonRiver(b,d,Math.min(d+500,z))},
    gyeongwonCrossings(kc).map(s=>'Gyeongwon-crossing-'+s.name))
  for(const code of ['K112','K115','K116'])pictures('hall '+code,kc,b=>gyeongwonHall(b,at(code),aprons(at(code)),labels,1.1))
  const {course:k1}=await trip('K1')
  const end=k1.stations.find(s=>s.stop.code==='161')
  pictures('incheon',k1,(b,more)=>incheonTerminal(b,end,labels,1.1,2*end.edge+end.width,[more(),more()],()=>{},more()))
  for(const [key,code] of [['Ke','A05'],['K9','902']])for(const dir of [1,-1]){
    const {course:c}=await trip(key,dir>0?0:-1,dir)
    pictures('gimpo '+key+dir,c,(b,more)=>gimpoTransfer(b,c.stations.find(s=>s.stop.code===code),labels,1.1,[more(),more()],more()))
  }
}
