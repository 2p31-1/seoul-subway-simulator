import test from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {gyeongchunSpans} from '../src/scene/gyeongchun-spans.ts'
import {barriers} from '../src/scene/verge.ts'
import '../src/scene/way.ts'

function course(key,dir){
  const {plan,tracks}=departure(db,key,dir>0?0:db[key].stops.length-1,dir)
  return new Course(plan.line,dir,tracks)
}
const paint=new MeshBasicMaterial()
const kit={has:()=>true,ownSign(){},dropSign(){},material:()=>paint}

test('the truss crossings are drawn once across streamed sections, clear of the tunnels',()=>{
  for(const key of ['Kf','KfG'])for(const dir of [1,-1]){
    const c=course(key,dir)
    for(const [code,from,to] of [['P137',-443,-347],['P134',1606,1690],['P132',-1884,-1802],['P131',-980,-811]]){
      const st=c.stations.find(s=>s.stop.code===code)
      const [a,z]=[st.d+dir*from,st.d+dir*to].sort((p,q)=>p-q)
      assert.ok(!c.tunnel(a)&&!c.tunnel(z),code)
      // Two streamed sections draw every panel once between them.
      const count=cuts=>{
        let vertices=0
        for(let i=1;i<cuts.length;i++){
          const b=new Batch(c,kit);gyeongchunSpans(b,cuts[i-1],cuts[i])
          b.finish()
          b.group.traverse(m=>{
            if(!m.isMesh)return
            const p=m.geometry.attributes.position,n=m.isInstancedMesh?m.count:1
            vertices+=p.count*n
          })
        }
        return vertices
      }
      const whole=count([a-40,z+40])
      assert.ok(whole>500,`${key} ${dir} ${code} ${whole}`)
      assert.equal(count([a-40,(a+z)/2+7,z+40]),whole)
    }
  }
})

test('the wave railing follows the river on both sides of Baegyang-ri',()=>{
  for(const dir of [1,-1]){
    const c=course('Kf',dir),st=c.stations.find(s=>s.stop.name==='백양리')
    for(const m of [-900,-500,500,900]){
      const d=st.d+dir*m
      assert.deepEqual(barriers(c,d-1,d+1).map(r=>[r.style,r.side]),[['waveRail',0]])
    }
  }
})
