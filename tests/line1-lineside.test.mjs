import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {departure} from '../src/seoul/network.ts'
import {Course} from '../src/course.ts'
import {gapAt,sidingAt} from '../src/scene/way.ts'
import {finishKeys} from '../src/scene/platform-finish.ts'
import {line1Lineside,linesideWalls} from '../src/scene/line1-lineside.ts'
import {lineside} from '../src/seoul/line1-lineside.ts'
import {sections} from '../src/seoul/noise.ts'

const db=JSON.parse(readFileSync('public/data/seoul.json','utf8'))
function course(key,dir){
  const {plan,tracks}=departure(db,key,dir===1?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}

test('walls beside Line 1 stay clear of the running roads and in one place both ways',()=>{
  const seen=new Set()
  for(const key of ['K1','K1S','K1D']){
    const spots=[1,-1].map(dir=>{
      const c=course(key,dir),walls=linesideWalls(c)
      assert.ok(walls.length)
      const found=new Map()
      for(const {pins,seed,style} of walls){
        assert.ok(sections[style])
        seen.add(seed)
        pins.forEach(([d,x,rise],i)=>{
          assert.ok([d,x,rise].every(Number.isFinite)&&(!i||d>pins[i-1][0]))
          for(const road of [0,gapAt(c,d),sidingAt(c,d),gapAt(c,d)-sidingAt(c,d)])
            assert.ok(Math.abs(x-road)>2.55,`${key} ${dir} wall ${seed} at ${d.toFixed(0)}: ${(x-road).toFixed(2)}`)
        })
        const p=pins[pins.length>>1],f=c.frame(p[0])
        ;(found.get(seed)??found.set(seed,[]).get(seed)).push([f.x-f.dz*p[1],f.z+f.dx*p[1]])
      }
      return found
    })
    assert.deepEqual([...spots[0].keys()],[...spots[1].keys()])
    for(const [seed,points] of spots[0]){
      const row=lineside[seed][3]
      for(const [x,z] of [...points,...spots[1].get(seed)]){
        let best=Infinity
        for(let i=2;i<row.length;i+=2){
          const [a,b,u,v]=row.slice(i-2,i+2),dx=u-a,dz=v-b
          const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz)))
          best=Math.min(best,Math.hypot(x-a-dx*t,z-b-dz*t))
        }
        assert.ok(best<.2,`wall ${seed} moved ${best}`)
      }
    }
  }
  assert.ok(seen.size>=lineside.length*.9)
})

test('buildings beside Line 1 use materials which every scene has',()=>{
  const common=new Set([...finishKeys,'base','steel','paint','cement','stone','glass','acrylic','absorber'])
  for(const dir of [1,-1]){
    const c=course('K1',dir),st=c.stations.find(s=>s.stop.name==='신길'),used=new Set()
    const note=key=>{used.add(key)}
    const pen=new Proxy({course:c,kit:{has:key=>key!=='Seoul foliage'},coord:()=>({x:0,y:0,z:0})},{get:(o,k)=>k in o?o[k]:note})
    line1Lineside(pen,st.d-300,st.d+300)
    assert.ok(used.has('wall-brick'))
    for(const key of used)assert.ok(common.has(key),key)
  }
})
