import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {railDecks} from '../src/scene/rail-ground.ts'
import {barriers} from '../src/scene/verge.ts'
import {archSite,cutSite,headwallSite,liftSite,openShoulder,ribAt} from '../src/scene/stations/bubal-arch.ts'

for(const dir of [1,-1])test('The orange arch before Bubal stands on its bridge '+dir,()=>{
  const {tracks,plan}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),s=archSite(c)
  assert.ok(railDecks(c).some(p=>p.a<s.a&&p.z>s.z))
  // Both sides carry the glazed screens under the far half of the arch.
  const far=dir>0?s.z:s.a
  const styles=barriers(c,far-1,far+1).filter(r=>r.style==='slateGlass').map(r=>Math.sign(r.side))
  assert.deepEqual([...new Set(styles)].sort(),[-1,1])
  // Nothing of the arch stands beyond the line's own chainage.
  const h=headwallSite(c),cut=cutSite(c)
  assert.ok(h&&Math.min(Math.abs(h.d-cut.a),Math.abs(h.d-cut.z))<6)
  assert.equal(c.tunnel(h.d+h.into*3),true)
  assert.equal(c.tunnel(h.d-h.into*3),false)
})
test('The leaning ribs clear the train and the contact wire',()=>{
  for(let i=0;i<=100;i++){
    const [y,out]=ribAt(i/100),inner=out-.62
    // Half width of the Korean structure gauge.
    if(y-1<5.2)assert.ok(inner>2.1,i+' '+inner)
    if(inner<1.9)assert.ok(y-.85>6.4,i+' '+y)
  }
})
for(const code of ['Kd','Kg','Kk'])test('Only the Gyeonggang Line has the arch '+code,()=>{
  const {tracks,plan}=departure(db,code,0,1),c=new Course(plan.line,1,tracks)
  assert.equal(archSite(c),undefined)
  assert.equal(headwallSite(c),undefined)
})

test('The new Suin section has no wire fence, unlike the old Ansan Line',()=>{
  const {tracks,plan}=departure(db,'Kd',0,1),c=new Course(plan.line,1,tracks)
  const at=code=>c.stations.find(s=>s.stop.code===code).d
  for(const code of ['K247','K248','K249','K250'])assert.ok(openShoulder(c,at(code)+500),code)
  for(const code of ['K246','K251','K254'])assert.ok(!openShoulder(c,at(code)+500),code)
})
for(const dir of [1,-1])test('The lift by the Samdong bank stands where the clear screen begins '+dir,()=>{
  const {tracks,plan}=departure(db,'Kh',dir>0?0:db.Kh.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),s=liftSite(c),d=(s.a+s.z)/2
  const at=q=>barriers(c,q-.5,q+.5).filter(r=>r.side===-dir).map(r=>r.style)
  assert.ok(at(d+dir*12).includes('bankGlass'),at(d+dir*12).join())
  assert.ok(at(d-dir*12).includes('bankMesh'),at(d-dir*12).join())
})
