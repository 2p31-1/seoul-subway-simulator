import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Station} from '../src/scene/station.ts'
import {pier,pierRow} from '../src/scene/stations/transfer-piers.ts'

test('round-cornered piers stand at the Yeonsinnae end of both Bulgwang platforms',()=>{
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K3',dir>0?0:db.K3.stops.length-1,dir),c=new Course(plan.line,dir,tracks),st=c.stations.find(s=>s.stop.code==='322')
    const m=new Station(c,{material:()=>({}),has:()=>true,ownSign(){},tile:{tile:1.2}},st,{},null,{}),b=m.batch,row=pierRow('K3/322'),piers=[]
    const place=b.place
    b.place=function(shape,key,d,x,y,w,h,l,color,...rest){if(color===row.color)piers.push({d,x,h});return place.call(this,shape,key,d,x,y,w,h,l,color,...rest)}
    m.platform();m.furniture()
    assert.equal(piers.length,row.count*2)
    const toward=c.stations.find(s=>s.stop.code==='321').d-st.d
    for(const {d,x,h} of piers){
      assert.ok((d-st.d)*Math.sign(toward)>60&&Math.abs(d-st.d)<st.half-3,`${d-st.d}`)
      const edge=x<0?-st.edge-x:x-(m.gap+st.edge)
      // Passengers and the guiding strip keep three metres to the doors.
      assert.ok(edge-pier.depth/2>3,`${edge}`)
      assert.ok(h>2.8)
    }
  }
})
