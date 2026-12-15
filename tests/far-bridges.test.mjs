import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import * as T from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {spans} from '../src/scene/bridges.ts'
import {setHanWater,hanWater} from '../src/scene/riverside.ts'
import {FarBridges} from '../src/scene/far-bridges.ts'
import {hanSpans,farBridgeDeck,hanDeckFloor,donghoApproach,donghoPier,deckOffset} from '../src/scene/han-crossings.ts'
import {roadGrade} from '../src/scene/road-grade.ts'
import {donghoTruss} from '../src/scene/dongho-truss.ts'
import {metroBridgeRoads,seoulBridge} from '../src/scene/seoul-bridges.ts'
import {magokBridge} from '../src/scene/magok.ts'
import {skylineFog} from '../src/scene/seoul-landmarks.ts'
import {Batch} from '../src/scene/geometry.ts'

const simple={line:{code:'Kc'},track:{}}
const [roads]=JSON.parse(gunzipSync(readFileSync('public/data/seoul-streets.bin')))
const crossing=name=>hanSpans.find(s=>s.name===name)
const point=(s,d,q=0)=>[s.a[0]+d*s.dx-(q+deckOffset(s,d))*s.dz,s.a[1]+d*s.dz+(q+deckOffset(s,d))*s.dx]
const setup=(c=simple)=>{
  const scene=new T.Scene()
  const f=new FarBridges(scene,c)
  const view=(x,z,d=0,mode='day')=>{
    f.update(x,z,mode,true,d)
    scene.updateMatrixWorld(true)
  }
  const mesh=name=>scene.getObjectByName(name)
  return {scene,f,mesh,view}
}
const fromBelow=(mesh,x,z,y=5.7)=>{
  const ray=new T.Raycaster(new T.Vector3(x,y,z),new T.Vector3(0,1,0))
  const hit=ray.intersectObject(mesh)[0]
  assert.ok(hit,'no deck above '+[x,z])
  return hit.point.y
}

test('each crossing reaches both banks, also at the two divided bridges',()=>{
  const data=gunzipSync(readFileSync('public/data/seoul-han-water.bin'))
  setHanWater(Uint8Array.from(data).buffer)
  const yangA=crossing('양화대교 북단'),yangB=crossing('양화대교 남단')
  assert.deepEqual(yangA.b,yangB.a)
  const northern=crossing('한강대교 북단'),southern=crossing('한강대교 남단')
  assert.equal(northern.spans,19)
  assert.equal(southern.spans,6)
  assert.ok(Math.abs(southern.length-381.3)<.5)
  assert.ok(Math.abs(Math.hypot(northern.b[0]-southern.a[0],northern.b[1]-southern.a[1])-163.8)<2)
  for(const s of hanSpans)for(const d of [0,s.length]){
    if(s===yangA&&d===s.length||s===yangB&&!d)continue
    for(const q of [-.47,0,.47])
      assert.equal(hanWater(...point(s,d,s.width*q)),false,s.name+' '+d+' '+q)
  }
})

test('the local road mesh occupies the bridge surface but crossing ramps keep their own supports',()=>{
  const a=[2850,4005,2875,4039,17,1],b=[2898,3999,2872,4018,14,1]
  assert.equal(farBridgeDeck(a,simple),true)
  assert.equal(farBridgeDeck(b,simple),false)
  assert.equal(farBridgeDeck([2850,4005,2875,4039,17,0],simple),false)
  assert.ok(Math.abs(hanDeckFloor(simple,a,2850,4005)-30.08)<.03)
  assert.equal(donghoApproach(simple,[3484,2745,3502,2777,7,1],3484,2745),28.4)
  const road=[3537,2842,3556,2875,7,1]
  assert.equal(farBridgeDeck(road,simple),true)
  assert.equal(farBridgeDeck(road,{line:{code:'K3'},track:{}}),false)
  const grade=roadGrade(simple,{ground:()=>6},{floor:()=>-Infinity},{'11,16':[a]})
  assert.equal(grade.known(b),undefined)
  assert.equal(grade.knownHeight(b[0],b[1]),undefined)
  assert.equal(grade.knownHeight(a[0],a[1]),grade.known(a).a)
  assert.ok(grade.known(a).a>30)
})

test('shore supports clear the transverse road strips in seoul-streets',()=>{
  const {f,view,mesh}=setup()
  const matrix=new T.Matrix4(),p=new T.Vector3(),scale=new T.Vector3(),q=new T.Quaternion()
  for(const s of hanSpans){
    view(s.x,s.z)
    const m=mesh(s.name)
    let supports=0
    for(let n=0;n<m.count;n++){
      m.getMatrixAt(n,matrix)
      matrix.decompose(p,q,scale)
      // Keep the broad piers reaching the riverbed. Narrow balusters,
      // crossheads, upper girders and vertical arch members are separate.
      if(p.y>18||scale.y<1.8||scale.z<1.8||p.y-Math.max(scale.x,scale.y,scale.z)*.51>6)continue
      supports++
      const {x,z}=p.applyMatrix4(m.matrixWorld)
      const u=Math.floor(x/250),v=Math.floor(z/250)
      for(let i=u-1;i<=u+1;i++)for(let j=v-1;j<=v+1;j++){
        for(const [a,b,g,h,w] of roads[i+','+j]??[]){
          const dx=g-a,dz=h-b
          if(Math.abs(dx*s.dx+dz*s.dz)>.97*Math.hypot(dx,dz))continue
          const t=Math.max(0,Math.min(1,((x-a)*dx+(z-b)*dz)/Math.max(1,dx*dx+dz*dz)))
          const gap=Math.hypot(a+t*dx-x,b+t*dz-z)-w/2
          assert.ok(gap>=2.4,s.name+' '+[x,z]+' '+gap)
        }
      }
    }
    assert.ok(supports>0,s.name)
  }
  f.dispose()
})

test('the shifted Oksu approaches keep both Ttukseom-ro carriageways open',()=>{
  const streets=roads['14,11'].filter(r=>r[4]===14&&!r[5])
  assert.ok(streets.length>1)
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K3',0,dir)
    const source=metroBridgeRoads(new Course(plan.line,dir,tracks),roads)
    const rows=source['14,11'].filter(([x,z,u,v])=>x===3519&&z===2810||
      x===3502&&z===2777||u===3527&&v===2770)
    assert.equal(rows.length,3)
    let columns=0
    for(const row of rows){
      const [x,z,u,v]=row,length=Math.hypot(u-x,v-z),d=donghoPier(row,length)
      if(d===null)continue
      columns++
      const cx=x+(u-x)*d/length,cz=z+(v-z)*d/length
      for(const [a,b,g,h,w] of streets){
        const dx=g-a,dz=h-b
        const t=Math.max(0,Math.min(1,((cx-a)*dx+(cz-b)*dz)/(dx*dx+dz*dz)))
        assert.ok(Math.hypot(a+dx*t-cx,b+dz*t-cz)>w/2+2.4)
      }
    }
    assert.equal(columns,2)
  }
})

test('Hallimmal-gil and its side street stay at the Oksu entrance under the two viaducts',()=>{
  const cell=roads['13,10']
  const lanes=cell.filter(([x,z])=>x===3468&&z===2731)
  const ramp=cell.find(([x,z])=>x===3466&&z===2704)
  assert.equal(lanes.length,2)
  const [x,z,u,v]=ramp,length=Math.hypot(u-x,v-z)
  const d=donghoPier(ramp,length),cx=x+(u-x)*d/length,cz=z+(v-z)*d/length
  for(const [a,b,g,h,w] of lanes){
    const dx=g-a,dz=h-b
    const t=Math.max(0,Math.min(1,((cx-a)*dx+(cz-b)*dz)/(dx*dx+dz*dz)))
    assert.ok(Math.hypot(a+t*dx-cx,b+t*dz-cz)>w/2+2.4)
  }
  for(const [code,raw] of [['K3',12.68],['Kc',23.5]]){
    const c={line:{code},track:{}}
    const grade=roadGrade(c,{ground:()=>raw},{floor:()=>-Infinity},{'13,10':cell})
    for(const row of lanes){
      assert.equal(grade.profile(row).a,13.3)
      assert.equal(grade.profile(row).b,13.3)
    }
    for(const x of [3456,3488])for(const z of [2688,2720,2752])
      assert.equal(grade.cut(x,z,13.14),13.14)
  }
})

test('Banghwa steel and pier materials use skyline haze without changing the Magok tracks',()=>{
  const {plan,tracks}=departure(db,'Ke',3,1)
  const c=new Course(plan.line,1,tracks)
  const {a,b}=spans(c).find(q=>c.frame(q.mid).x> -14000)
  const materials=new Map()
  const kit={
    has:key=>materials.has(key),
    set:(key,m)=>materials.set(key,m),
    material(key){
      if(!materials.has(key))materials.set(key,new T.MeshBasicMaterial())
      return materials.get(key)
    }
  }
  const batch=magokBridge(new Batch(c,kit),a,b)
  for(const key of ['paint','steel','cement','strip']){
    const m=kit.material('Banghwa '+key),shader={fragmentShader:'#include <fog_fragment>'}
    assert.notEqual(m,kit.material(key))
    m.onBeforeCompile(shader)
    assert.ok(shader.fragmentShader.includes(skylineFog))
    assert.ok(batch.group.children.some(o=>o.material===m))
  }
  batch.dispose()
  for(const m of materials.values())m.dispose()
})

test('the low-poly level preserves the navigation arch and shoulder over Jamsu',()=>{
  const {view,f,mesh}=setup()
  const s=crossing('반포대교')
  for(const offset of [0,4800]){
    view(s.x+offset,s.z)
    const m=mesh(s.name)
    const peak=fromBelow(m,...point(s,s.length*.475))
    const ordinary=fromBelow(m,...point(s,s.length*.175))
    assert.ok(peak>12.2&&peak<15&&ordinary>6&&ordinary<9)
    assert.ok(peak-ordinary>5.7)
    for(const lateral of [-6,0,6])for(const delta of [-7,0,7])
      assert.ok(fromBelow(m,...point(s,s.length*.475+delta,lateral))>12.2)
  }
  f.dispose()
})

test('Gyeongwon trains have clear spans under Hannam and Dongho including the platform side',()=>{
  const {view,mesh,f}=setup()
  for(const [name,near,rail] of [['한남대교',50,17.9],['동호대교',58,16.1]]){
    const s=crossing(name)
    view(s.x,s.z)
    for(const d of [near-10,near,near+10])for(const q of [-12,-4,0,4,12]){
      const hit=fromBelow(mesh(name),...point(s,d,q))
      assert.ok(hit>rail+7.5,name+' '+hit)
    }
  }
  f.dispose()
})

test('Dongho keeps five crowns and open wire clearance on both Line 3 approaches and from the bank',()=>{
  const s=crossing('동호대교')
  for(const coarse of [true,false]){
    const peaks=new Set()
    let ties=0
    donghoTruss((a,x,y,b,u,v,w,h)=>{
      if(y>15)peaks.add(a)
      if(x*u<0){
        assert.ok(Math.min(y,v)-Math.max(w,h)/2>8.5)
        ties++
      }else assert.ok(Math.abs(x)-w/2>(coarse?4.3:4.5))
    },coarse)
    assert.deepEqual([...peaks],[415,495,575,655,728])
    assert.equal(ties>0,!coarse)
  }
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,'K3',0,dir)
    const c=new Course(plan.line,dir,tracks)
    const {a,b}=spans(c)[0]
    const batch=new Batch(c,{})
    const ties=[]
    batch.add=batch.finish=batch.sweep=()=>{}
    batch.rod=(key,p,q)=>{
      if(key!=='paint'||Math.abs(p.distanceTo(q)-9.9)>.001)return
      const centre=p.clone().lerp(q,.5)
      const d=(centre.x-s.a[0])*s.dx+(centre.z-s.a[1])*s.dz
      const rail=c.frame(dir>0?a+d-20:b-(d-20)).y
      assert.ok(centre.y>rail+8.5)
      ties.push(d)
    }
    seoulBridge(batch,a,b)
    assert.ok(ties.length>50)
    assert.ok(Math.abs(Math.min(...ties)-356.5)<2)
    assert.ok(Math.abs(Math.max(...ties)-788.3)<2)
  }
})

test('each line swaps only its own distant crossing for the detailed model, in both directions',()=>{
  for(const [key,name] of [
    ['K1','한강철교'],['K1D','한강철교'],['K2','당산철교'],['K2','잠실철교'],
    ['K3','동호대교'],['K4','동작대교'],['K7','청담대교'],['Ke','마곡대교'],['Ke','방화대교']
  ])for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,0,dir)
    const c=new Course(plan.line,dir,tracks)
    const s=crossing(name),{f,mesh,view}=setup(c)
    const q=spans(c).find(q=>{
      const p=c.frame(q.mid)
      return Math.hypot(p.x-s.x,p.z-s.z)<(name==='방화대교'?2100:570)
    })
    assert.ok(q,name)
    view(s.x,s.z,q.a-2161)
    assert.equal(mesh(name)?.visible,true)
    view(s.x,s.z,q.mid)
    assert.equal(mesh(name)?.visible,false)
    view(s.x,s.z,q.b+2161)
    assert.equal(mesh(name)?.visible,true)
    f.dispose()
  }
})

test('far mode reduces geometry, retains night lighting and uses one instanced draw per crossing',()=>{
  const {view,f,mesh,scene}=setup()
  const s=crossing('한강대교 남단')
  view(s.x,s.z)
  const near=mesh(s.name)
  const daylight=near.instanceColor.array.slice()
  view(s.x,s.z,0,'night')
  assert.notDeepEqual(near.instanceColor.array,daylight)
  view(s.x+2600,s.z)
  const far=mesh(s.name)
  assert.ok(far.count<near.count*.4)
  view(s.x+1980,s.z)
  assert.equal(mesh(s.name),far)
  const drawn=scene.children[0].children.filter(m=>m.visible)
  assert.ok(drawn.every(m=>m.isInstancedMesh&&m.count===m.instanceColor.count))
  assert.equal(new Set(drawn.map(m=>m.name)).size,drawn.length)
  assert.ok(drawn.reduce((n,m)=>n+m.count*12,0)<50000)
  f.update(s.x,s.z,'day',false,0)
  assert.equal(scene.children[0].visible,false)
  f.dispose()
  assert.equal(scene.children.length,0)
})
