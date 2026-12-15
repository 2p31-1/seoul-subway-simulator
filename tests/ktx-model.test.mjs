import {test} from 'node:test'
import assert from 'node:assert/strict'
import {intercityLengths,makeIntercity} from '../src/train/intercity.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {overhead,origin,span} from '../src/scene/catenary.ts'

for(const [kind,count,length] of [['ktx',20,388],['sancheon',10,201]]){
  test(kind+' has two oppositely facing power cars, one bogie at every articulated joint',()=>{
    const t=makeIntercity(kind)
    assert.equal(t.cars.length,count)
    assert.equal(t.lengths,intercityLengths(kind))
    assert.ok(Math.abs(t.lengths.reduce((a,b)=>a+b)-length)<.001)
    const meshes=t.cars.map(c=>c.children[0])
    assert.ok(t.cars.every(c=>c.children.length===1))
    assert.equal(meshes[0].geometry,meshes.at(-1).geometry)
    assert.equal(meshes[0].rotation.y,0)
    assert.equal(meshes.at(-1).rotation.y,Math.PI)
    assert.notEqual(meshes[0].material,meshes.at(-1).material)
    let d=0,triangles=0
    const axles=new Set(),joints=[]
    for(const [i,mesh] of meshes.entries()){
      const g=mesh.geometry,p=g.attributes.position,centre=d+t.lengths[i]/2
      assert.ok(p.array.every(Number.isFinite))
      assert.ok(g.boundingBox.min.y>-.001)
      assert.equal(Math.abs(g.boundingBox.max.y-getTrainSpec('K1').wire)<.001,i===0||i===count-1)
      triangles+=g.index.count/3
      for(let j=0;j<p.count;j++)if(p.getY(j)<.001){
        const z=p.getZ(j)*Math.cos(mesh.rotation.y)
        axles.add(Math.round((centre+z)*1000))
      }
      d+=t.lengths[i]
      if(i>=1&&i<count-2)joints.push(d)
    }
    // Two unshared bogies per power car, two outside trailer bogies and
    // one Jacobs bogie at every internal joint, with two axles each.
    assert.equal(axles.size,(joints.length+6)*2)
    for(const joint of joints)for(const delta of [-1.05,1.05])
      assert.ok(axles.has(Math.round((joint+delta)*1000)))
    assert.ok(triangles<25000)
    t.dispose()
  })
}

test('Contact strips clear the stagger and touch the model wire on canted corridors',()=>{
  for(const [kind,key] of [['ktx','K1'],['sancheon','K1G'],['eum','Kh'],['eum','Kf'],['cheongryong','Kc'],['mugunghwa','K1S'],['itx','K1']]){
    const t=makeIntercity(kind),train=getTrainSpec(key)
    const shoe=t.cars.map(c=>c.children[0].geometry).find(g=>g.boundingBox.max.y>4.45)
    assert.ok(shoe)
    const p=shoe.attributes.position,xs=[]
    for(let i=0;i<p.count;i++)if(Math.abs(p.getY(i)-train.wire)<.001)xs.push(p.getX(i))
    assert.ok(xs.length>0)
    for(const roll of [-.074,0,.074]){
      const c={line:{train,code:key},frame:()=>({roll}),layoutSign:()=>1}
      for(const d of [origin,origin+span/2,origin+span]){
        const {x,y}=overhead(c,d,0)
        const z=x*Math.cos(roll)+y*Math.sin(roll)
        assert.ok(Math.min(...xs)<z&&Math.max(...xs)>z)
        assert.ok(Math.abs(y*Math.cos(roll)-x*Math.sin(roll)-shoe.boundingBox.max.y)<.001)
      }
    }
    t.dispose()
  }
})

test('Simultaneous departures share resources without sharing transforms or releasing a neighbour',()=>{
  for(const type of ['ktx','sancheon','eum','cheongryong','itx','mugunghwa']){
    const a=makeIntercity(type),b=makeIntercity(type)
    const materials=new Set(),geometries=new Set()
    for(const [i,c] of a.cars.entries()){
      assert.notEqual(c,b.cars[i])
      const mesh=c.children[0],twin=b.cars[i].children[0]
      assert.equal(mesh.geometry,twin.geometry)
      assert.equal(mesh.material,twin.material)
      materials.add(mesh.material)
      geometries.add(mesh.geometry)
    }
    assert.ok(geometries.size<a.cars.length)
    const resources=[...geometries,...materials]
    let disposals=0
    for(const resource of resources)resource.addEventListener('dispose',()=>disposals++)
    a.dispose()
    a.dispose()
    assert.equal(disposals,0)
    b.dispose()
    assert.equal(disposals,resources.length)
  }
})
