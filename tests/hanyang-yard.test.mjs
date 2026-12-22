import {test} from 'node:test'
import assert from 'node:assert/strict'
import {auditCourse} from '../scripts/seoul/audit-ocs.mjs'
import {gapAt} from '../src/scene/way.ts'
import {hanyangOuter,hanyangOverlay,hanyangSide,hanyangYard} from '../src/scene/hanyang-yard.ts'

for(const key of ['K4','Kd'])for(const dir of [1,-1]){
  test('Hanyang loops rejoin the running roads and the short spur ends on its bank '+key+' '+dir,()=>{
    const course=auditCourse(key,dir),st=course.stations.find(s=>s.stop.name==='한대앞')
    const tracks=[],stops=[]
    hanyangYard({course,
      sweep(material,a,z,profile,color,tile,step,axis){
        if(material==='stone')tracks.push({a,z,axis})
      },
      box(material,d,x){
        if(material==='paint')stops.push([d,x])
      }
    },st)
    assert.equal(tracks.length,3)
    // Line 4 runs between the islands, so its outer roads stand outside
    // the running pair; Suin-Bundang trains use the outer roads themselves.
    assert.equal(hanyangOuter(course,st.d)<-8,key==='K4')
    const edge=(d,side)=>side<0?hanyangOuter(course,d):gapAt(course,d)-hanyangOuter(course,d)
    for(const [i,track] of tracks.entries()){
      const side=i===1?dir:-dir
      const {a,z,axis}=track
      const start=dir===1?a:z,end=dir===1?z:a
      assert.ok(Math.abs(axis(start)-edge(start,side))<1e-6)
      if(i<2){
        assert.ok(Math.abs(axis(end)-edge(end,side))<1e-6)
        assert.ok(Math.abs(axis(st.d)-edge(st.d,side)-side*4.05)<1e-6)
      }else{
        assert.deepEqual(stops,[[end,axis(end)]])
        assert.ok(hanyangSide(course,end,side)>6)
      }
      for(let d=a;d<=z;d+=1){
        const offset=(axis(d)-edge(d,side))*side
        assert.ok(offset>=-1e-6&&offset<=hanyangSide(course,d,side)+1e-6)
      }
    }
    // These mapped segments had stood on separate cut-off pillars.
    for(const row of [[-11065.2,28332.8,-11054.7,28345.9],[-11045.2,28351.4,-11055.5,28338]])
      assert.equal(hanyangOverlay(course,row,()=>11),null)
    const approach=[-10837.4,28623.6,-10827.2,28636.5]
    const lead=hanyangOverlay(course,approach,()=>11)
    if(key==='Kd')assert.equal(lead,null)
    else{
      const end=st.d-238.5*dir,outer=course.frame(end)
      const q=dir>0?edge(end,1):edge(end,-1)
      assert.ok(Math.hypot(lead.row[0]-outer.x+q*outer.dz,lead.row[1]-outer.z-q*outer.dx)<.15)
      assert.ok(Math.abs(lead.y+.593-outer.y)<.01)
    }
  })
}
