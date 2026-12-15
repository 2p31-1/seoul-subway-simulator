import assert from 'node:assert/strict'
import {test} from 'node:test'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {overhead,support} from '../src/scene/catenary.ts'
import {rigidOcs,rigidSection} from '../src/scene/rigid-ocs.ts'

for(const dir of [1,-1]){
  const {plan,tracks}=departure(db,'Kg',0,dir)
  const c=new Course(plan.line,dir,tracks)

  test('Shinbundang changes from a centred R-bar to wire at the Gwanggyo portal, direction '+dir,()=>{
    const portal=c.track.zones[1][0]
    for(const st of c.stations)assert.equal(rigidSection(c,st.d),st.stop.code!=='D19')
    assert.equal(rigidSection(c,portal-dir*.001),true)
    assert.equal(rigidSection(c,portal+dir*.001),false)
    const d=portal+dir*10
    assert.equal(rigidOcs({course:c},d,d+1,()=>0,5.86),false)
    const h=c.line.train.wire,roll=c.frame(portal).roll*c.layoutSign(portal)
    const p=overhead(c,portal,0)
    assert.equal(p.x,-h*Math.sin(roll))
    assert.equal(p.y,h*Math.cos(roll))
    support({course:c},portal-dir*10,[0,4.3],-3,7)
  })

  test('Shinbundang 10 m cantilevers and 12 m joints stay on banked bars across mesh cells, direction '+dir,()=>{
    const h=c.line.train.wire
    let a=1200
    while(a<30000&&Math.abs(c.frame(a).roll)<.02)a+=10
    assert.ok(a<30000)
    for(const axis of [()=>0,d=>4.3+.01*(d-a)]){
      const arms=[],joints=[],clips=[]
      const b={course:c,frame:d=>c.frame(d),
        sweep(_k,_a,_z,profile,_c,_t,_s,shift,_l,bank){
          assert.equal(shift,axis)
          assert.equal(bank,true)
          assert.ok(Math.min(...profile.map(p=>p[1]))>=h)
        },
        place(_g,_k,d){arms.push(d)},
        box(_k,d,x,y,w,_h,l){
          if(l===.51)joints.push(d)
          if(w===.168)clips.push({d,x,y})
        }}
      const cuts=[a,Math.ceil((a-1)/12)*12+1,a+30,a+60]
      for(let i=1;i<cuts.length;i++)assert.equal(rigidOcs(b,cuts[i-1],cuts[i],axis,5.86),true)
      assert.deepEqual(arms,[a,a+10,a+20,a+30,a+40,a+50])
      assert.deepEqual(joints,Array.from({length:5},(_,i)=>cuts[1]+12*i))
      assert.equal(clips.length,arms.length)
      for(const {d,x,y} of clips){
        const roll=c.frame(d).roll*c.layoutSign(d)
        assert.equal(x,axis(d)-(h+.142)*Math.sin(roll))
        assert.equal(y,(h+.142)*Math.cos(roll))
      }
    }
  })
}
