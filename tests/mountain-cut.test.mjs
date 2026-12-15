import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import {Course} from '../src/course.ts'
import {departure} from '../src/seoul/network.ts'
import {Batch} from '../src/scene/geometry.ts'
import {mountainPortal,mountainSection} from '../src/scene/mountain-tunnel.ts'
import {vergeLand} from '../src/scene/verge.ts'
import {gapAt,isTube} from '../src/scene/way.ts'
import db from '../public/data/seoul.json' with {type:'json'}

function portal(code,station,dir,x,z,road){
  const {plan,tracks}=departure(db,code,db[code].stops.findIndex(s=>s[1]===station),dir)
  const c=new Course(plan.line,dir,tracks)
  const [d,inside]=c.track.zones.find(([s,v],i,zones)=>{
    const p=c.frame(s)
    return i&&zones[i-1][1]!==v&&Math.hypot(p.x-x,p.z-z)<15
  })
  assert.ok(mountainSection(c,d))
  const into=inside?1:-1,single=isTube(c,d),gap=single?0:gapAt(c,d)
  const p=c.frame(d),mid=gap/2
  const material=new T.MeshBasicMaterial({side:T.DoubleSide})
  const b=new Batch(c,{material:()=>material})
  // A steep cut with a road parallel to or crossing the centreline.
  const along=(x,z)=>((x-p.x)*p.dx+(z-p.z)*p.dz)*into
  const across=(x,z)=>((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d)-mid
  const ground=(x,z)=>p.y-13+Math.max(0,along(x,z)-105)*.8
  const clear=(x,z,w)=>!road(along(x,z),across(x,z),w*.63)
  vergeLand.set(c,{ground,plantingClear:clear})
  let trees=0
  b.add=(_,key,m)=>{
    if(key!=='Seoul foliage')return
    const [x,y,z]=m.elements.slice(12)
    assert.ok(clear(x,z,3),'tree intersects the road')
    if(Math.abs(along(x,z))<17&&y<p.y+(single?5.6:7.2)){
      const width=Math.hypot(...m.elements.slice(8,11))
      assert.ok(Math.abs(across(x,z))>mid+3+.6*width,'tree intersects the opening')
    }
    trees++
  }
  mountainPortal(b,d,gap,single)
  b.finish()
  assert.ok(trees>0)
  const ray=new T.Raycaster()
  function height(t,q){
    const point=b.coord(d+t*into,mid+q,0)
    ray.set(point.clone().add(new T.Vector3(0,90,0)),new T.Vector3(0,-1,0))
    const hit=ray.intersectObject(b.group)[0]
    assert.ok(hit,`gap at ${station} ${t} m, offset ${q}`)
    return hit.point.y-point.y
  }
  return {height,single,dispose(){b.dispose();material.dispose()}}
}

test('Maseok east portal buries both flanks without filling the mouth or the village road',()=>{
  for(const [station,dir] of [['마석',1],['대성리',-1]]){
    const {height,dispose}=portal('Kf',station,dir,31166,-10133,(_,q,r)=>Math.abs(q+dir*32)<2.5+r)
    assert.ok(height(0,0)<-.35)
    for(const t of [1,12,46,80,104]){
      assert.ok(height(t,0)>7.2)
      assert.ok(height(t,-32*dir)<-10)
      for(const side of [-1,1]){
        assert.ok(height(t,side*7)>-5)
        assert.ok(height(t,side*42)<-10)
      }
    }
    dispose()
  }
})
test('Sinnae road crossing has cover above the vault but below the roadway',()=>{
  const {height,dispose}=portal('Kf','신내',1,11326,-5991,(s,q,r)=>s>40-r&&s<103+r)
  for(const t of [45,62,88,99]){
    assert.ok(height(t,0)>7.2)
    for(const q of [-4,0,4])assert.ok(height(t,q)<9.1)
  }
  dispose()
})
test('Surisan double track and Cheongsan single bore merge back into the hillside',()=>{
  for(const [code,station,x,z,single] of [['K4','수리산',-4809,24705,false],['K1','청산',8026,-47149,true]]){
    const site=portal(code,station,1,x,z,()=>false)
    assert.equal(site.single,single)
    assert.ok(site.height(0,0)<-.35)
    assert.ok(site.height(1,0)>(single?5.6:7.2))
    for(const side of [-1,1])assert.ok(site.height(22,side*42)<-10)
    site.dispose()
  }
})
