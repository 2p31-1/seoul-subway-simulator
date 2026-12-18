// gyeongin-station.ts: 경인선 섬식 승강장과 개봉 건넘선.
import {expressFence,gyeonginAprons,gyeonginBed,gyeonginSiding,gaebongAt,getGaebong,gaebongJunction} from '../../../../src/scene/gyeongin-station.ts'
import {chunks,course,drawn,sample} from './lines.mjs'
import {course as booked} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=booked(key,dir,type),plan=getGaebong(c),st=c.stations.find(s=>s.stop.code==='143')
  const probe=d=>{
    const g=gaebongAt(c,d)
    return g?[g.left(d),g.right(d),g.gap(d),g.siding(d),...g.roads.map(f=>f(d)),...g.links.map(f=>f(d))]:null
  }
  const rail=(b,a,z,x,axis,korean,banked)=>b.sweep('chrome',a,z,[[x-.03,0],[x+.03,0]],0xffffff,1,1.6,axis,undefined,banked&&korean)
  const siding=c.stations.filter(s=>/^1[456]/.test(s.stop.code)&&s.siding)
  return {input,output:{
    plan:plan?[plan.a,plan.z,plan.start,plan.end]:null,
    probe:sample(st.d-1200,st.d+1200,37,probe),
    siding:siding.map(s=>[-200,-90,0,60,140].map(t=>gyeonginSiding(s,s.d+t,4.3))),
    aprons:siding.map(s=>gyeonginAprons(s,12.4,-3.1).map(a=>[a.left,a.right,a.fence])),
    bed:drawn(c,b=>gyeonginBed(b,st.d-40,st.d+30,d=>-4-d*.0001,d=>9+d*.0002)),
    fence:drawn(c,b=>{expressFence(b,st.d-31,st.d+20,-1.7,-1,1.1);expressFence(b,st.d-31,st.d+20,5.7,1,1.1)}),
    junction:plan?chunks(c,Math.min(plan.start,plan.end)-30,Math.max(plan.start,plan.end)+30,60,(b,a,z)=>gaebongJunction(b,a,z,plan,rail)):null
  }}
}
export default list
