import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Batch,random} from '../src/scene/geometry.ts'
import {streetTree,streetTrees} from '../src/scene/street-trees.ts'
import {indexStreets} from '../src/scene/street-finish.ts'
import {atEntrance,entrances} from '../src/scene/subway-entrances.ts'

const terrain={ground:()=>12,water:()=>false,onTrack:()=>false}
const open={floor:()=>-Infinity}
function draw(patch={},land=terrain,clearance=open,roads=[]){
  const kit={has:()=>true,material:name=>new T.MeshStandardMaterial({name})}
  const b=new Batch({},kit)
  indexStreets(kit,roads)
  const opts={at:(d,q,y)=>new T.Vector3(d,12+y,q),edge:6,sign:1,side:2.56,
    from:0,to:48,width:12,yaw:Math.PI/2,lampAt:Infinity,crossingAt:Infinity,
    blocked:()=>false,seed:random(43),...patch}
  streetTrees(b,land,clearance,opts)
  b.finish()
  const parts=name=>b.group.children.filter(m=>m.material.name===name)
  const pit=parts('Street grate')[0]
  const matrices=[]
  if(pit)for(let i=0;i<pit.count;i++){
    const m=new T.Matrix4()
    pit.getMatrixAt(i,m)
    matrices.push(m)
  }
  return {matrices,b,parts}
}

test('tree pits follow both sidewalk grades between the kerb and tactile strip',()=>{
  for(const sign of [-1,1]){
    const at=(d,q,y)=>new T.Vector3(d,12+y+d*.017,q)
    const {matrices,b}=draw({sign,edge:sign*6,at},terrain,open,[[0,0,48,0,12]])
    assert.equal(matrices.length,5)
    for(const m of matrices)for(const side of [-.5,.5])for(const end of [-.5,.5]){
      const p=new T.Vector3(side,0,end).applyMatrix4(m)
      assert.ok(Math.abs(p.y-12-p.x*.017-.146)<.00001)
      assert.ok(p.z*sign-6>.19&&p.z*sign-6<1.475)
    }
    b.dispose()
  }
})

test('street planting leaves rail, traffic, crossings, shelters and lamp posts clear',()=>{
  const {matrices}=draw({crossingAt:5,lampAt:14,blocked:(d,r)=>Math.abs(d-24)<r},terrain,open,[[34,0,34,20,5]])
  assert.equal(matrices.length,1)
  assert.ok(matrices[0].elements[12]>40)
  for(const patch of [{water:()=>true},{onTrack:()=>true},{ground:()=>12.5},{ground:()=>8}]){
    assert.equal(draw({},{...terrain,...patch}).b.group.children.length,0)
  }
  assert.equal(draw({},terrain,{floor:()=>20}).matrices.length,0)
  assert.equal(draw({side:1.64,width:8,edge:4}).matrices.length,0)
})

test('campus rows use taller crowns, shared meshes and deterministic spacing',()=>{
  const at=(d,q,y)=>new T.Vector3(8156+d,12+y,2880+q)
  const a=draw({at}),other=draw({at}),city=draw()
  assert.equal(a.matrices.length,6)
  assert.deepEqual(a.matrices,other.matrices)
  assert.equal(a.b.group.children.length,3)
  assert.equal(a.parts('Seoul foliage')[0].count,6)
  assert.equal(a.parts('Seoul bark')[0].count,24)
  assert.equal(a.parts('Street grate')[0].geometry,city.parts('Street grate')[0].geometry)
  for(const {b} of [a,other,city])b.dispose()
})

test('a street over a buried station keeps its trees, and a shallow box clears them',async t=>{
  const page=globalThis.document
  const pen=()=>new Proxy({},{get:(o,k)=>k==='measureText'?()=>({width:10}):k in o?o[k]:()=>pen(),set:(o,k,v)=>(o[k]=v,true)})
  globalThis.document={createElement:()=>({width:1,height:1,style:{},getContext:pen})}
  t.after(()=>globalThis.document=page)
  const {RoadTile}=await import('../src/scene/seoul-roads.ts')
  const trees=roof=>{
    const made={},kit={material:n=>made[n]??=new T.MeshStandardMaterial({name:n}),has:()=>true,set(){},keep:x=>x}
    const course={line:{code:'K3'},track:{}},grove=new Batch(course,kit)
    const land={ground:()=>12,roadBase:()=>12,water:()=>false,onTrack:()=>false}
    // Far from every mapped entrance.
    const row=[90000,90000,90000,90048,12,0,1,1,0,1,0,0]
    new RoadTile(grove,[row],land,{floor:()=>roof},new T.Scene())
    const pit=grove.finish().group.children.find(m=>m.material.name==='Street grate')
    return pit?.count??0
  }
  const plain=trees(-Infinity)
  assert.ok(plain>=6)
  assert.equal(trees(2),plain)
  assert.equal(trees(11.2),0)
})

test('posts and trees stay out of the entrances and the paving before the first step',()=>{
  for(const e of entrances){
    assert.ok(atEntrance(e.x,e.z,.3),e.station+' '+e.exit)
    const reach=e.length/2+1.2
    assert.ok(atEntrance(e.x-Math.sin(e.yaw)*reach,e.z-Math.cos(e.yaw)*reach,.3),e.station+' '+e.exit)
  }
  assert.ok(!atEntrance(90000,90000,1))
  assert.equal(draw({taken:()=>true}).matrices.length,0)
  assert.ok(draw({taken:()=>false}).matrices.length>0)
})

test('the species of a row follows the nearest station with a photograph',()=>{
  const at=name=>entrances.find(e=>e.station===name)
  const of=name=>{const e=at(name);return streetTree(e.x,e.z)}
  for(const name of ['주엽','경마공원','둔촌오륜','새말','구파발','잠원','쌍문','미아사거리','샛강','가오리','삼양사거리','신사','혜화','남태령','정부과천청사','수리산','등촌','신목동','약수','수유','미아','여의도','송산'])
    assert.ok(at(name)&&of(name),name)
  assert.equal(of('백석'),undefined)
  assert.equal(streetTree(90000,90000),undefined)
  // A metasequoia narrows to its tip, a plane tree is broad at the top.
  const top=k=>{const p=k.shape.attributes.position;let r=0;for(let i=0;i<p.count;i++)if(p.getY(i)>.99)r=Math.max(r,Math.hypot(p.getX(i),p.getZ(i)));return r}
  assert.ok(top(of('주엽'))<.1&&top(of('신사'))>.45)
  for(const k of [of('주엽'),of('신사'),of('수유')])assert.ok(k.foot>2.5&&k.height[0]>k.foot+2)
})
