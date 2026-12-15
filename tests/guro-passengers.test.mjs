import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {Passengers} from '../src/scene/passengers.ts'

for(const dir of [1,-1])test('Guro approach keeps a mid-exchange crowd off the tracks '+dir,()=>{
  const {plan,tracks}=departure(db,'K1',dir===1?0:db.K1.stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.code==='141')
  const scene=new T.Scene(),people=new Passengers(scene)
  const spec=c.line.train,cars=Array.from({length:spec.count},()=>new T.Group())
  const train={...spec,cars}
  const sim={course:c,current:st,position:st.d,phase:'open',doors:1,speed:0,stage:1.6,
    plan:{service:{}},serviceTime:8*3600}
  const draw=offset=>{
    sim.position=st.d+offset
    cars.forEach((car,i)=>{
      const p=c.coach(sim.position+c.halfTrain-spec.length*(i+.5))
      car.position.set(p.x,p.y,p.z)
      car.rotation.set(p.pitch,p.yaw,0,'YXZ')
    })
    people.update(train,sim,0,new T.Vector3(),true)
    return scene.children.filter(m=>m.visible&&m.name==='승강장 승객').flatMap(m=>
      Array.from({length:m.count},(_,i)=>{
        const matrix=new T.Matrix4()
        m.getMatrixAt(i,matrix)
        return new T.Vector3().setFromMatrixPosition(matrix)
      }))
  }
  // Moving the train without advancing the exchange must also invalidate
  // the cached instance positions. The platform queue remains visible.
  const crossing=draw(0)
  const queue=draw(-280)
  assert.ok(queue.length>0&&crossing.length>queue.length)
  const slots=cars.flatMap((_,i)=>spec.doors.flatMap(dz=>[-1,1].map(lane=>{
    const d=st.d+c.halfTrain-spec.length*(i+.5)-dz+lane*1.03
    return c.place(d,c.doorSide(st)*(st.edge+1.04),spec.floor-.026)
  })))
  for(const p of queue)assert.ok(slots.some(q=>p.distanceTo(q)<.005))
  assert.equal(draw(0).length,crossing.length)
  people.dispose()
})

test('Seoul express through tracks at Guro have no boarding queue',()=>{
  const runs=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
  for(const dir of [1,-1]){
    const run=runs.find(r=>r[1]==='서울 급행'&&r[2]==='K1S'&&r[3]===dir)
    const {plan,tracks}=departure(db,'K1S',run[4][0][0],dir,{run,at:0,runs:[],day:0})
    const c=new Course(plan.line,dir,tracks),st=c.stations.find(p=>p.stop.code==='141')
    const spec=c.line.train,cars=Array.from({length:spec.count},()=>new T.Group())
    const scene=new T.Scene(),people=new Passengers(scene)
    const sim={course:c,plan,serviceTime:8*3600,phase:'driving',position:st.d-280,speed:12}
    people.update({...spec,cars},sim,0,new T.Vector3(),true)
    assert.ok(cars[0].children.some(m=>m.visible))
    assert.ok(!scene.children.some(m=>m.visible&&m.name==='승강장 승객'))
    people.dispose()
  }
})
