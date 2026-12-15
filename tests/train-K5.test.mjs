import {test} from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,kinds} from '../src/train/geometry.ts'
import {placard} from '../src/train/printing.ts'
import {woojinFace,woojinGear,woojinNumbers} from '../src/train/woojin.ts'

const material=new MeshBasicMaterial({side:DoubleSide})
const coatings=Object.fromEntries(kinds.map(kind=>[kind,material]))

test('Line 5 side numbers stay on the fixed panel beside each inner door on both branches',()=>{
  for(const route of ['K5','K5M']){
    const f=getTrainSpec(route)
    for(let index=0;index<f.count;index++){
      const coach=new CoachMesh(false)
      woojinNumbers(coach,f,index)
      const {position,uv}=coach.build(coatings,'plates').getObjectByName('plates / atlas').geometry.attributes
      const [u,v]=placard['woojin'+index]
      assert.equal(position.count,16)
      for(let i=0;i<position.count;i+=4){
        assert.ok(Math.abs(uv.getX(i)-u)<1e-6&&Math.abs(uv.getY(i)-(1-v))<1e-6)
        const x=position.getX(i),a=position.getZ(i),b=position.getZ(i+1)
        assert.ok(Math.abs(x)>f.width/2&&(b-a)*x<0)
        for(const d of f.doors){
          assert.ok(Math.max(a,b)<d-f.doorWidth/2||Math.min(a,b)>d+f.doorWidth/2)
        }
      }
    }
  }
})

test('5101 and 5001 have a continuous broad windscreen between solid upper and lower masks',()=>{
  const f=getTrainSpec('K5')
  const g={half:f.width/2,front:-f.length/2+.48,cabBack:-f.length/2+2.21,eave:f.height-.251}
  for(const rear of [false,true]){
    const coach=new CoachMesh(!rear,false,rear)
    woojinFace(coach,f,g,rear)
    woojinGear(coach,f,-f.length/2,f.floor-.332)
    const group=coach.build(coatings,'cab')
    const at=(x,y)=>{
      const origin=new Vector3(x,f.floor+y,-f.length/2-1)
      return new Raycaster(origin,new Vector3(0,0,1),0,1.5).intersectObject(group)[0]?.object.name
    }
    for(const x of [-1.28,-.3,0,.3,1.28]){
      assert.equal(at(x,1.51),'cab / glass')
      assert.equal(at(x,.91),'cab / body')
      assert.equal(at(x,2.06),'cab / body')
    }
    for(const x of [-1.46,1.46])assert.equal(at(x,1.51),'cab / body')
  }
})
