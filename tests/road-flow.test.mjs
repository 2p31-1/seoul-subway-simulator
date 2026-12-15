import {test} from 'node:test'
import assert from 'node:assert/strict'
import {RoadFlow,aspect,vehicleHalf} from '../src/scene/road-flow.ts'
import {walking} from '../src/scene/road-crossing.ts'
import {lanes} from '../src/scene/road-traffic.ts'

test('perpendicular traffic clears before the shared pedestrian phase',()=>{
  for(let t=0;t<180;t+=.25){
    assert.notEqual(aspect(t,0)+aspect(t,1),'greengreen')
    for(const width of [7,17,27])for(let id=0;id<3;id++){
      const p=walking(t,width,id)
      if(!p.active||Math.abs(p.q)>width/2)continue
      for(const axis of [0,1])assert.equal(aspect(t,axis),'red')
    }
  }
})

test('two-way queue stays behind the stop bar across OSM edges and restarts on green',()=>{
  const road={dx:1,dz:0,a:8,b:8,z:0,width:7,forward:1,back:1,freeway:false,salt:872,entry:0,exit:0}
  const a=lanes({...road,x:0,length:175,offset:0})
  const b=lanes({...road,x:175,length:175,offset:175})
  a[0].stop=171
  a[1].stop=179
  const flow=new RoadFlow()
  let queue=0,moving=0
  for(let t=0;t<=108;t+=.5){
    flow.update([a,b],t,t===72)
    const prev=new Map()
    flow.each((lane,f,kind,seed,slow)=>{
      const pos=lane.offset+lane.length*f,half=vehicleHalf[kind]
      const last=prev.get(lane.sign)
      if(last!==undefined)assert.ok((last-pos)*lane.sign>half)
      prev.set(lane.sign,pos-half*lane.sign)
      if(t>=63&&t<88){
        assert.ok(pos+half<=171.01||pos-half>=178.99)
        if(slow&&t===80)queue++
      }
      if(t>92&&!slow&&Math.abs(pos-175)<3)moving++
    })
  }
  assert.ok(queue>4)
  assert.ok(moving>2)
})

test('opposing carriageways share a continuous walk over the median',async()=>{
  const {crossingPairs,walkerLocation}=await import('../src/scene/road-crossing.ts')
  const east={x:-3122,y:20,z:5815,width:17,dx:1,dz:0,forward:5,back:0,axis:0,divided:true,grade:.008}
  const west={...east,x:-3121,z:5797,y:20.18,dx:-1}
  const overpass={...west,y:25}
  const pairs=crossingPairs([east,overpass,west])
  assert.equal(pairs.get(east),west)
  assert.equal(pairs.get(west),east)
  assert.equal(pairs.has(overpass),false)
  for(const a of [east,west]){
    const b=pairs.get(a)
    for(let i=0;i<3;i++){
      const before=walkerLocation(a,b,60,i,1)
      let last=before
      for(let t=60;t<88;t+=.1){
        const p=walkerLocation(a,b,t,i,1)
        assert.ok(Math.hypot(p.x-last.x,p.z-last.z,p.y-last.y)<.33)
        last=p
      }
      assert.ok(Math.abs(before.z-a.z)>8.5&&Math.abs(last.z-b.z)>8.5)
      assert.ok((before.z-last.z)*a.dx>35)
    }
  }
})

test('a split source in the zebra never injects drivers during a walk',()=>{
  const lane=lanes({x:0,z:0,dx:1,dz:0,length:90,a:8,b:8,width:7,forward:1,back:1,
    freeway:false,salt:207,offset:12,entry:0,exit:0})[0]
  lane.stop=10
  const flow=new RoadFlow()
  for(let time=58;time<=87;time++){
    flow.update([[lane]],time)
    flow.each((l,t)=>assert.ok(t*l.length>8))
  }
})

test('Saechang-ro split carriageway waits for the adjacent crosswalk, keeping the overpass free',()=>{
  // OSM chain 2263 starts alongside the zebra of chain 6883.
  const base={x:-937.5,z:3975.7,dx:-13,dz:-15.6,forward:4,back:0,width:14,
    a:20,b:20,salt:2263,offset:0,freeway:false,entry:0,exit:-.13}
  const length=Math.hypot(base.dx,base.dz)
  const span={...base,dx:base.dx/length,dz:base.dz/length,length}
  const approach=lanes(span)[3]
  const overpass=lanes({...span,a:26,b:26,salt:2161})[3]
  const crossing={x:-949.35,y:20,z:3980.59,dx:.8137,dz:.5812,axis:0,width:14}
  const other=lanes({...span,x:-961.8,z:3971.7,dx:crossing.dx,dz:crossing.dz,salt:6883,crossing})[0]
  const flow=new RoadFlow()
  let deck=0,go=0
  for(let t=63;t<115;t+=.5){
    flow.update([[approach,overpass,other]],t)
    flow.each(lane=>{
      if(lane===approach){assert.ok(t>=90);go++}
      if(lane===overpass&&t<88)deck++
    })
  }
  assert.ok(deck>0&&go>0)
})

test('street paint and pavement share a deterministic weathered surface across lighting changes',async()=>{
  const {roadMaterials,roadWearMap,streetLighting,painted,asphalt}=await import('../src/scene/street-finish.ts')
  const {ShaderLib,RepeatWrapping}=await import('three')
  const materials=new Map()
  const kit={keep:t=>t,set:(k,m)=>materials.set(k,m),has:k=>materials.has(k)}
  roadMaterials(kit)
  const base=materials.get(asphalt),paint=materials.get(painted)
  assert.equal(base.map,paint.map)
  assert.equal(base.map.wrapS,RepeatWrapping)
  assert.equal(base.map.wrapT,RepeatWrapping)
  assert.equal(base.map.image.data.length,512*512*4)
  let repairs=0
  const pixels=base.map.image.data
  const repeat=roadWearMap()
  assert.deepEqual(repeat.image.data,pixels)
  repeat.dispose()
  for(let k=3;k<pixels.length;k+=4)if(pixels[k]>128)repairs++
  assert.ok(repairs>500&&repairs<9000)
  const compile=mat=>{
    const shader={...ShaderLib.standard,uniforms:{}}
    mat.onBeforeCompile(shader)
    return shader.uniforms.roadRain
  }
  const rain=compile(base),version=base.version
  assert.equal(compile(paint),rain)
  streetLighting(kit,'day','rain')
  assert.deepEqual(rain.value.toArray(),[1,1])
  streetLighting(kit,'night','rain')
  assert.ok(rain.value.x===1&&rain.value.y<.25)
  streetLighting(kit,'day','clear')
  assert.equal(rain.value.x,0)
  assert.equal(base.version,version)
  base.map.dispose();base.dispose();paint.dispose()
})
