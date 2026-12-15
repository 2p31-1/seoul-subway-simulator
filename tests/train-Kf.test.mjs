import {test} from 'node:test'
import assert from 'node:assert/strict'
import {DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh} from '../src/train/geometry.ts'
import * as gyeongchun from '../src/train/photo/Kf.ts'
import * as gyeonggang from '../src/train/photo/Kh.ts'

const material=new MeshBasicMaterial({side:DoubleSide})
const build=m=>m.build({body:material,glass:material,atlas:material},'car')
const hit=(object,x,y)=>new Raycaster(new Vector3(x,y,-8.54),new Vector3(0,0,-1)).intersectObject(object)
for(const [code,model] of [['Kf',gyeongchun],['Kh',gyeonggang]]){
  const f=getTrainSpec(code),g={front:-f.length/2+.48,eave:f.height-.251,half:f.width/2}
  for(const rear of [false,true])test(code+' curved windscreen, clear sightlines, coupler and '+(rear?'markers':'headlamps'),()=>{
    const m=new CoachMesh(true,false,rear)
    model.face(m,f,g,rear)
    const parts=build(m)
    const body=parts.getObjectByName('car / body'),glass=parts.getObjectByName('car / glass')
    for(const part of parts.children){
      const {min,max}=part.geometry.boundingBox
      assert.ok(min.y>.17&&max.y<f.height+.001)
      assert.ok(max.x<=g.half+.01&&min.x>=-g.half-.01)
      assert.ok(part.geometry.attributes.position.array.every(Number.isFinite))
    }
    const depths=[]
    for(const x of [0,.27,.54,.98]){
      assert.equal(hit(body,x,2.48).length,0)
      const pane=hit(glass,x,2.48)[0]
      assert.ok(pane)
      depths.push(pane.point.z)
    }
    assert.deepEqual(depths,depths.toSorted((a,b)=>a-b))
    assert.ok(depths.at(-1)-depths[0]>.04)
    assert.ok(hit(body,.653,2.48).length)
    assert.ok(body.geometry.boundingBox.min.z<-f.length/2-.2)
    const {position,railFinish,color}=body.geometry.attributes
    const sides=new Set()
    for(let i=0;i<position.count;i++){
      if(railFinish.getZ(i)<225)continue
      const x=position.getX(i),y=position.getY(i)
      assert.ok(Math.abs(y-(rear?1.81:1.609))<.1)
      assert.equal(color.getY(i)<.15,rear)
      sides.add(Math.sign(x))
    }
    assert.equal(sides.size,2)
  })

  test(code+' side paint and pressed ribs leave the glazing clear on both sides',()=>{
    for(const sign of [-1,1]){
      const m=new CoachMesh()
      const z0=f.doors[0]+f.doorWidth/2,z1=f.doors[1]-f.doorWidth/2
      model.stripe(m,f,sign*g.half,z0,z1,true)
      const body=build(m).getObjectByName('car / body')
      assert.ok(body)
      const {position}=body.geometry.attributes
      for(let i=0;i<position.count;i++){
        const y=position.getY(i)-f.floor,z=position.getZ(i)
        assert.ok(z>=z0-.001&&z<=z1+.001)
        if(y>.82&&y<1.734)assert.ok(Math.abs(z-(z0+z1)/2)>1.005)
      }
    }
  })
}
