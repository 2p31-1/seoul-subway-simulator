import {test} from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,kinds,led,light} from '../src/train/geometry.ts'
import {placard} from '../src/train/printing.ts'
import {face,stripe} from '../src/train/photo/K8.ts'

const f=getTrainSpec('K8')
const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48}
function build(t,m){
  const material=new MeshBasicMaterial({side:DoubleSide})
  const model=m.build(Object.fromEntries(kinds.map(k=>[k,material])),'K8')
  t.after(()=>{
    material.dispose()
    model.children.forEach(mesh=>mesh.geometry.dispose())
  })
  for(const mesh of model.children){
    for(const a of Object.values(mesh.geometry.attributes))assert.ok(a.array.every(Number.isFinite))
  }
  return model
}

for(const rear of [false,true])test('K8 '+(rear?'tail':'head')+' keeps the horizon clear and lights the correct lamp pair',t=>{
  const m=new CoachMesh(!rear,false,rear),cards=[],lamps=[]
  const card=m.card.bind(m),round=m.round.bind(m)
  m.card=(finish,rect,...args)=>{cards.push(rect);card(finish,rect,...args)}
  m.round=(finish,color,S,x,y,w,...args)=>{
    if((finish===led||finish===light)&&w>.15)lamps.push([finish,Math.abs(x)])
    round(finish,color,S,x,y,w,...args)
  }
  face(m,f,g,rear)
  const model=build(t,m)
  for(const x of [-.403,0,.403]){
    const ray=new Raycaster(new Vector3(x,f.floor+1.39,-f.length/2+1.819),new Vector3(0,0,-1))
    const hits=ray.intersectObject(model)
    assert.ok(hits.length>0)
    assert.ok(hits.every(hit=>hit.object.name==='K8 / glass'))
  }
  for(const rect of [placard.destination,placard.service,rear?placard.tailNumber:placard.number]){
    assert.ok(cards.some(([u,v])=>u===rect[0]&&v===rect[1]))
  }
  assert.equal(lamps.length,2)
  for(const [finish,x] of lamps){
    assert.equal(finish,rear?led:light)
    assert.ok(rear?x>.91:x<.91)
  }
})

test('K8 sliding leaves carry the same pinstripe as the bodyshell, below all glazing',t=>{
  for(const side of [-1,1]){
    const m=new CoachMesh()
    m.slide=[.65,0]
    stripe(m,f,side*(g.half-.029),-.65,0)
    const shape=build(t,m).children[0].geometry
    const p=shape.getAttribute('position'),c=shape.getAttribute('color')
    const motion=shape.getAttribute('railSlide')
    let pink=0,white=0
    for(let i=0;i<p.count;i++){
      assert.ok(p.getY(i)<f.floor+.777&&p.getY(i)>f.floor)
      assert.ok(p.getX(i)*side<g.half)
      assert.ok(Math.abs(motion.getX(i)-.65)<.0001)
      if(c.getY(i)>.5)white++
      if(c.getX(i)>c.getY(i)*2)pink++
    }
    assert.ok(white>0&&pink>white)
  }
})
