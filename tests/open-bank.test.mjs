import {test} from 'node:test'
import assert from 'node:assert/strict'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {cutting,grassEdge,openBankAt} from '../src/scene/open-bank.ts'
import {railDecks} from '../src/scene/rail-ground.ts'
import {Batch} from '../src/scene/geometry.ts'
import {viaduct} from '../src/scene/way.ts'

const kit={material:()=>({}),has:()=>false,keep:x=>x,set:key=>key,tile:{}}
const course=(dir,route='K3')=>{
  const {plan,tracks}=departure(db,route,dir===1?0:db[route].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const near=(c,code)=>c.stations.find(s=>s.stop.code===code).d
const parts=(c,d)=>{
  const b=new Batch(c,kit,'test'),keys=[],sweep=b.sweep.bind(b),box=b.box.bind(b)
  b.sweep=(key,a,z,p,color,...rest)=>{keys.push([key,color]);sweep(key,a,z,p,color,...rest)}
  b.box=(key,d,x,y,w,h,l,color)=>{keys.push([key,color]);box(key,d,x,y,w,h,l,color)}
  viaduct(b,d-2,d+2)
  return keys
}
const parapet=k=>k.some(([key,color])=>key==='cement'&&color===0xdadbd7)
test('the Ilsan section keeps grass shoulders and leaves the parapet on its bridges',()=>{
  for(const dir of [1,-1]){
    const c=course(dir),daegok=near(c,'314')
    for(const d of [daegok-dir*500,daegok+dir*420]){
      assert.ok(openBankAt(c,d)&&!railDecks(c).some(s=>d>=s.a&&d<s.z))
      const k=parts(c,d)
      assert.ok(!parapet(k)&&k.some(([key])=>key==='stone'))
    }
    const deck=railDecks(c).find(s=>openBankAt(c,s.a+20)&&s.z-s.a>300)
    assert.ok(parapet(parts(c,deck.a+20)))
    assert.ok(!openBankAt(c,near(c,'340')))
  }
})
test('the cutting towards Hwajeong has pale concrete walls on both sides',()=>{
  for(const dir of [1,-1]){
    const c=course(dir),k=parts(c,near(c,'314')+dir*1100)
    assert.ok(k.filter(([key,color])=>key==='cement'&&color===cutting.wall).length>=2)
    assert.ok(!k.some(([,color])=>color===0x958d82))
  }
})
test('line 3 runs above the fields before the cutting towards Hwajeong and after the one from it',()=>{
  for(const dir of [1,-1]){
    const c=course(dir),h=d=>c.frame(d).y-c.surfaceLevel(d)
    const from=near(c,'314'),to=near(c,'315')
    for(const u of [300,500,700,900,1000])assert.ok(h(from+dir*u)>1,dir+' '+u)
    assert.ok(h(from+dir*1200)<0)
    for(const u of [1450,1550])assert.ok(h(to+dir*u)>.8,dir+' '+u)
    // The points join the station levels without a step.
    for(let d=Math.min(from,to)-50;d<Math.max(from,to)+50;d+=2)assert.ok(Math.abs(c.surfaceLevel(d+2)-c.surfaceLevel(d))<.2)
  }
})
test('between Banwol and Sangnoksu only the listed cells lose the parapet',()=>{
  for(const dir of [1,-1]){
    const c=course(dir,'K4'),[p,q]=[near(c,'447'),near(c,'448')]
    const cells=Array.from({length:19},(_,i)=>p+(q-p)*(i+1)/20)
    for(const d of cells)assert.ok(openBankAt(c,d))
    const open=cells.filter(d=>!c.tunnel(d)&&Math.min(Math.abs(d-p),Math.abs(d-q))>160&&!railDecks(c).some(s=>d>=s.a-4&&d<s.z+4))
    assert.ok(open.length>=4)
    for(const d of open)assert.ok(!parapet(parts(c,d)))
    assert.ok(!openBankAt(c,near(c,'449')+(near(c,'450')-near(c,'449'))/2))
  }
})

test('Gyeyang keeps grass beside its roads instead of a parapet, in both directions',()=>{
  for(const dir of [1,-1]){
    const c=course(dir,'Ka'),at=near(c,'I110')
    for(const t of [-450,-250,0]){
      const k=parts(c,at+dir*t)
      assert.ok(!parapet(k),`${dir} ${t}`)
      assert.ok(k.some(([key])=>key==='rail-bank'),`${dir} ${t}`)
    }
    assert.ok(parapet(parts(c,at+dir*400)))
    // The level strip opens and closes without a step.
    for(const t of [-640,130])assert.ok(grassEdge(c,at+dir*t)<.01)
    assert.ok(Math.abs(grassEdge(c,at)-3.2)<.01)
  }
})
