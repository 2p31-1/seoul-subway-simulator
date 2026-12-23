import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {onPlatform} from '../src/scene/sidetrack-support.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))

test('masts of the mapped sidings keep off both platforms and may stand beyond them',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K1S',dir===1?0:db.K1S.stops.length-1,dir),c=new Course(plan.line,dir,tracks)
    const at=(d,v)=>{const f=c.frame(d);return onPlatform(c,f.x-f.dz*v,f.z+f.dx*v)}
    for(const name of ['오산','서정리']){
      const st=c.stations.find(s=>s.stop.name===name),gap=gapAt(c,st.d),siding=sidingAt(c,st.d)
      for(const k of [-.9,-.3,.4,.9]){
        const d=st.d+st.half*k
        assert.ok(at(d,siding/2)&&at(d,gap-siding/2),name+' island')
      }
      // Line 1 stands on the inner side of two high islands outside its tracks.
      const reach=st.edge+st.width
      for(const [road,s] of [[Math.min(0,gap),-1],[Math.max(0,gap),1]]){
        assert.ok(at(st.d,road+s*3),name+' high island')
        assert.ok(!at(st.d,road+s*(reach+1)),name+' beyond it')
      }
      assert.ok(!at(st.d+st.half+20,siding/2))
    }
    const side=c.stations.find(s=>s.stop.name==='세마')
    assert.equal(side.layout,'side')
    const roads=[0,gapAt(c,side.d),sidingAt(c,side.d),gapAt(c,side.d)-sidingAt(c,side.d)]
    assert.ok(at(side.d,Math.min(...roads)-side.edge-1)&&at(side.d,Math.max(...roads)+side.edge+1))
  }
})
