// The packaged simulation against the web modules run directly, with the
// same commands at the same instants.
import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import db from '../../../../public/data/seoul.json' with {type:'json'}
import {departure} from '../../../../src/seoul/network.ts'
import {Course} from '../../../../src/course.ts'
import {Simulation} from '../../../../src/simulation.ts'
import {loadDynamics} from '../../../../src/seoul/dynamics.ts'
import {launch} from './harness.mjs'

await loadDynamics(readFileSync(new URL('../../../../public/wasm/rail_core.wasm',import.meta.url)))
for(const [route,dir,station] of [['K3',1,'옥수'],['K4',1,'사당'],['K7',-1,'도봉산'],['K1',1,'종각'],['K9X',1,'가양']])
test('웹 시뮬레이션과 위치·속도가 같다 '+route+' '+station,async()=>{
  const app=await launch({query:'?'+new URLSearchParams({route,station,dir}),prefs:{muted:true}})
  await app.start()
  const a=app.sim
  const {plan,tracks}=departure(db,route,a.plan.start,dir)
  const b=new Simulation(new Course(plan.line,dir,tracks),plan,'drive')
  for(const key of ['elapsed','stage','position'])b[key]=a[key]
  // Too fast on a curve, the train derails. The scene works out how long that
  // takes, and only the game has one.
  b.events=event=>{
    if(event==='derail'){const {duration,impacts}=a.derailment;Object.assign(b.derailment,{duration,impacts})}
  }
  const same=at=>{
    for(const key of ['position','speed','accel','notch','doors','phase','derailRisk','distanceTravelled','autoBraking'])
      assert.equal(a[key],b[key],at+' s '+key)
    assert.equal(a.changeover?.notice,b.changeover?.notice)
    assert.equal(a.brakes.regen,b.brakes.regen)
  }
  const commands={0:s=>s.useDoor(),5:s=>s.setNotch(5),40:s=>s.setNotch(0),55:s=>s.setNotch(-4),62:s=>s.setNotch(3),
    90:s=>s.setNotch(-7),100:s=>s.setNotch(2),130:s=>s.setNotch(-9)}
  for(let t=0;t<170;t++){
    for(const s of [a,b]){commands[t]?.(s);for(let i=0;i<60;i++)s.step(1/60)}
    same(t)
  }
  assert.ok(a.distanceTravelled>300)
})
