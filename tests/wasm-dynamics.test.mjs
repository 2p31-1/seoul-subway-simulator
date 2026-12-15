import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {test} from 'node:test'
import {dynamics,fallback,loadDynamics} from '../src/seoul/dynamics.ts'

test('shipped Rust module reproduces service, coast, emergency and slope integration',async()=>{
  const bytes=readFileSync(new URL('../public/wasm/rail_core.wasm',import.meta.url))
  assert.equal(await loadDynamics(bytes),'wasm')
  assert.notEqual(dynamics,fallback)
  for(const v of [0,.005,1,10.9,11,11.1,20,38,50]){
    for(const grade of [-.035,-.012,0,.012,.035]){
      for(let notch=-9;notch<=5;notch++){
        const run=core=>{
          const a=core.acceleration(v,grade,3.2,3.5,notch)
          const change=core.slew(.2,a,1/60,notch===-9?6:2.9)
          const end=core.velocity(v,change,1/60,37)
          return [a,change,end,core.travel(v,end,1/60),core.resistance(v),core.traction(v,2.5),core.rolling(v,grade)]
        }
        assert.deepEqual(run(dynamics),run(fallback))
      }
    }
  }
})
test('unavailable WebAssembly has an equivalent local fallback',async t=>{
  const cold=await import('../src/seoul/dynamics.ts?missing')
  t.mock.method(console,'warn',()=>{})
  assert.equal(await cold.loadDynamics(new Uint8Array(0)),'js')
  assert.equal(cold.dynamics,cold.fallback)
})
