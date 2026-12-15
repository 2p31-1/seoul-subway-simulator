import test from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import {placard} from '../src/train/printing.ts'
import * as Km from '../src/train/photo/Km.ts'
import * as Kl from '../src/train/photo/Kl.ts'
import * as Kp from '../src/train/photo/Kp.ts'

const surface=new MeshBasicMaterial({side:DoubleSide})
const coatings={body:surface,glass:surface,atlas:surface}
for(const [code,{face,stripe}] of Object.entries({Km,Kl,Kp})){
  const f=getTrainSpec(code),half=f.width/2,nose=-f.length/2,D=f.doorWidth
  const front=nose+.48,cabBack=Math.min(f.doors[0]-D/2-.135,nose+2.21)
  const space={half,front,cabBack,eave:f.height-.251}

  test(code+' curved glass leaves a clear view and the two ends show distinct plates',()=>{
    for(const distant of [false,true])for(const rear of [false,true]){
      const m=new CoachMesh(!distant,distant)
      const regions=[]
      const card=m.card.bind(m)
      m.card=(material,rect,...points)=>{
        regions.push(rect)
        card(material,rect,...points)
      }
      face(m,f,space,rear)
      const has=([x,y])=>regions.some(([u,v])=>u===x&&v===y)
      assert.ok(has(placard.destination))
      if(code==='Kp')assert.ok(has(placard.service))
      assert.equal(has(placard.number),!rear)
      assert.equal(has(placard.tailNumber),rear)
      const group=m.build(coatings,code)
      for(const mesh of group.children)
        assert.ok(mesh.geometry.attributes.position.array.every(Number.isFinite))
      const body=group.getObjectByName(code+' / body')
      const glass=group.getObjectByName(code+' / glass')
      glass.geometry.computeBoundingBox()
      assert.ok(glass.geometry.boundingBox.getSize(new Vector3()).z>.05)
      assert.ok(body.geometry.index.count/3<(distant?3200:5000))
      const eye=new Vector3(code==='Kl'?0:-f.width*.129,f.floor+1.39,nose+1.819)
      for(const slope of [-.08,0,.08]){
        const ray=new Raycaster(eye,new Vector3(0,slope,-1).normalize())
        assert.ok(ray.intersectObject(glass).length)
        assert.equal(ray.intersectObject(body).length,0)
      }
    }
  })

  test(code+' both side bands clear the cab, passenger and sliding door windows',()=>{
    for(const side of [-1,1])for(const [a,b,inset] of [
      [front,cabBack,0],
      [f.doors[0]+D/2,f.doors[1]-D/2,0],
      [f.doors[0]-D/2+.006,f.doors[0]-.008,.029],
      [f.doors[0]+.008,f.doors[0]+D/2-.006,.029]
    ]){
      const m=new CoachMesh()
      stripe(m,f,side*(half-inset),a,b)
      const group=m.build(coatings,code)
      const hits=y=>new Raycaster(new Vector3(side*2,f.floor+y,(a+b)/2),
        new Vector3(-side,0,0)).intersectObject(group).length
      assert.ok(hits(.745))
      for(const height of [.88,1.2,1.65])assert.equal(hits(height),0)
    }
  })
}
