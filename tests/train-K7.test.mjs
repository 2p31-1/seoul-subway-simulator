import assert from 'node:assert/strict'
import {test} from 'node:test'
import {Ray,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,led,pane} from '../src/train/geometry.ts'
import {face,stripe} from '../src/train/photo/K7.ts'
import {placard} from '../src/train/printing.ts'

const f=getTrainSpec('K7')
const g={front:-f.length/2+.48,eave:f.height-.251,half:f.width/2}
function end(rear,detailed){
  const m=new CoachMesh(detailed,!detailed,rear)
  const lamps=[],panes=[],cards=[]
  const quad=m.quad.bind(m),card=m.card.bind(m)
  m.quad=(material,colour,...points)=>{
    if(material===led)lamps.push({colour,x:points[0][0]})
    if(material===pane)panes.push(points[0])
    quad(material,colour,...points)
  }
  m.card=(material,region,...points)=>{
    cards.push(region)
    card(material,region,...points)
  }
  face(m,f,g,rear)
  return {m,lamps,panes,cards}
}
for(const detailed of [true,false])test('Line 7 curved windscreen and head/tail lamp positions, detailed='+detailed,()=>{
  for(const rear of [false,true]){
    const {m,lamps,panes,cards}=end(rear,detailed)
    assert.ok(panes.some(p=>p[0]<-1.35)&&panes.some(p=>p[0]>1.35))
    const depth=panes.map(p=>p[2])
    assert.ok(Math.max(...depth)-Math.min(...depth)>.14)
    for(const s of [-1,1]){
      const side=lamps.filter(p=>Math.sign(p.x)===s)
      assert.ok(side.length)
      assert.ok(side.every(({x,colour})=>rear?Math.abs(x)>.9&&colour===0xe10613:Math.abs(x)<.9&&colour===0xffe9bd))
    }
    for(const rect of [placard.destination,placard.service,rear?placard.tailNumber:placard.number])
      assert.ok(cards.some(([u,v])=>u===rect[0]&&v===rect[1]))
    const {pos,index}=m.data.body
    assert.ok(pos.every(Number.isFinite))
    assert.ok(pos.some((p,i)=>i%3===1&&p<.25),'missing deep skirt')
    assert.ok(pos.some((p,i)=>i%3===2&&p<-f.length/2-.2),'missing coupler')
    // Clear the view through the large pane across the driver and desk.
    const ray=new Ray(),v=new Vector3(),a=new Vector3(),b=new Vector3(),c=new Vector3()
    for(const x of [.08,.29,.67])for(const dx of [-.25,0,.25]){
      ray.origin.set(x,f.floor+1.39,-f.length/2+1.819)
      ray.direction.set(dx,0,-1).normalize()
      for(let i=0;i<index.length;i+=3){
        a.fromArray(pos,index[i]*3);b.fromArray(pos,index[i+1]*3);c.fromArray(pos,index[i+2]*3)
        assert.equal(ray.intersectTriangle(a,b,c,false,v),null)
      }
    }
  }
})

test('Line 7 waist stripes stay under the glazing and move with each door',()=>{
  for(const side of [-1,1])for(const moving of [false,true]){
    const m=new CoachMesh(),x=side*(g.half-(moving?.029:0))
    if(moving)m.slide=[-.642,0]
    stripe(m,f,x,-4,-3.3)
    const {pos,motion}=m.data.body
    assert.ok(pos.length>=36)
    for(let i=0;i<pos.length;i+=3){
      assert.ok(pos[i]*side>Math.abs(x)&&pos[i]*side<Math.abs(x)+.006)
      assert.ok(pos[i+1]<f.floor+.75)
      assert.equal(motion[2*i/3],moving?-.642:0)
    }
  }
})
