import {test} from 'node:test'
import assert from 'node:assert/strict'
import {MeshBasicMaterial} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/K9.ts'
import {placard} from '../src/train/printing.ts'

const f=getTrainSpec('K9')
const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48}
const material=new MeshBasicMaterial()
const build=mesh=>mesh.build({body:material,glass:material,atlas:material},'917').children.map(m=>m.geometry)
test('Line 9 has a wide driving pane to the right and a separate left cab escape window',()=>{
  for(const rear of [false,true])for(const distant of [false,true]){
    const m=new CoachMesh(!distant,distant,rear)
    face(m,f,g,rear)
    const [body,glass,atlas]=build(m)
    const {position:p,color,railFinish}=body.attributes
    const lit=new Set()
    for(let i=0;i<p.count;i++){
      assert.ok(Number.isFinite(p.getZ(i)))
      assert.ok(Math.abs(p.getX(i))<=g.half+.01)
      assert.ok(p.getY(i)>.12&&p.getY(i)<f.height+.01)
      if(railFinish.getZ(i)<64)continue
      lit.add(Math.sign(p.getX(i)))
      assert.ok(rear?p.getY(i)<1.7:p.getY(i)>3.1)
      assert.equal(color.getY(i)<.15,rear)
    }
    assert.equal(lit.size,2)
    const {position:w}=glass.attributes
    const panes=[[],[]]
    for(let i=0;i<w.count;i++){
      if(glass.attributes.uv.getX(i)>1)continue // Exclude headlamp halos.
      panes[w.getX(i)<-.67?0:1].push(w.getX(i))
    }
    const widths=panes.map(a=>Math.max(...a)-Math.min(...a))
    assert.ok(widths[0]>.42&&widths[0]<.55)
    assert.ok(widths[1]>1.7&&widths[1]<1.9)
    const u=atlas.attributes.uv
    const plate=rear?placard.tailNumber:placard.number
    assert.ok(Array.from({length:u.count},(_,i)=>u.getX(i)).some(v=>Math.abs(v-plate[0])<1e-5))
    for(const buffer of [body,glass,atlas])buffer.dispose()
  }
})

test('gold livery on both sliding leaves stays below the door windows',()=>{
  for(const side of [-1,1])for(const dir of [-1,1]){
    const m=new CoachMesh()
    const door=f.doors[0],edge=door+dir*f.doorWidth/2
    m.slide=side>0?[0,dir*.642]:[dir*.642,0]
    stripe(m,f,side*(g.half-.029),Math.min(door,edge),Math.max(door,edge))
    const [sig]=build(m)
    const {position:p,railSlide}=sig.attributes
    assert.ok(p.count>=20)
    for(let i=0;i<p.count;i++){
      assert.ok(p.getY(i)<f.floor+.8)
      assert.ok(Math.abs(railSlide.getX(i)+railSlide.getY(i)-dir*.642)<.0001)
      assert.ok(Math.abs(p.getZ(i)-door)<=f.doorWidth/2+.001)
    }
    sig.dispose()
  }
})
