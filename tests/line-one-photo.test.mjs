import test from 'node:test'
import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
import {Box3,DoubleSide,MeshBasicMaterial,Raycaster,Vector3} from 'three'
import {getTrainSpec,lineOneCars} from '../src/train/fleet.ts'
import {CoachMesh,kinds,led} from '../src/train/geometry.ts'
import {korailNose} from '../src/train/korail.ts'
import {placard} from '../src/train/printing.ts'

// Resolve the older extensionless imports in the shared shell and equipment.
const hooks=registerHooks({resolve(specifier,context,next){
  const local=context.parentURL?.endsWith('.ts')&&/^\.\.?\/[^.]+$/.test(specifier)
  return next(local?specifier+'.ts':specifier,context)
}})
const {carSpace,sidesAndDoors}=await import('../src/train/shell.ts')
const {equipment}=await import('../src/train/equipment.ts')
hooks.deregister()

const material=new MeshBasicMaterial({side:DoubleSide})
const coatings=Object.fromEntries(kinds.map(kind=>[kind,material]))
function cab(id,rear=false,full=false){
  const f=getTrainSpec('K1',id),g=carSpace(f,true)
  const m=new CoachMesh(!rear,rear,rear)
  korailNose(m,f,g,rear)
  if(full){
    equipment(m,f,g,true)
    sidesAndDoors(m,f,g,true,rear)
  }
  const group=m.build(coatings,id)
  const cast=(origin,dir)=>new Raycaster(new Vector3(...origin),new Vector3(...dir),0,2).intersectObject(group)[0]
  const front=(x,y)=>cast([x,y,-f.length/2-1],[0,0,1])
  const side=(d,y,z=.224)=>cast([d*(g.half+1),y,g.front+z],[-d,0,0])
  return {front,side,group}
}

test('Line 1 crew access post divides only the two older windscreens',()=>{
  for(const id of lineOneCars){
    const {front}=cab(id)
    for(const x of [-.704,0,.704]){
      const post=x>0&&!id.startsWith('312')
      assert.equal(front(x,2.654)?.object.name,id+(post?' / body':' / glass'))
    }
    assert.equal(front(0,2.942)?.object.name,id+(id.startsWith('312')?' / glass':' / body'))
  }
})

test('Only the Cube has set numbers on its two solid cab corners',()=>{
  for(const id of lineOneCars){
    const {side}=cab(id,false,true)
    for(const d of [-1,1]){
      const hit=side(d,2.212)
      if(id==='312025'){
        assert.equal(hit.object.name,id+' / atlas')
        assert.ok(Math.abs(hit.uv.x-(placard.setNumber[0]+placard.setNumber[2]/2))<.01)
      }else assert.equal(hit.object.name,id+' / body')
      assert.equal(side(d,2.61).object.name,id+' / body')
      assert.equal(side(d,2.47,.84).object.name,id+' / glass')
    }
  }
})

test('Line 1 fully open doors leave the crew windows clear on both sides of both cabs',()=>{
  for(const id of lineOneCars)for(const reverse of [false,true]){
    const f=getTrainSpec('K1',id),m=new CoachMesh(false)
    sidesAndDoors(m,f,carSpace(f,true),true,reverse)
    const group=m.build(coatings,id)
    for(const d of [-1,1]){
      const channel=d*(reverse?-1:1)>0?1:0
      let crew=-Infinity,door=Infinity
      for(const part of group.children){
        const {position,railSlide}=part.geometry.attributes
        for(let i=0;i<position.count;i++){
          if(position.getX(i)*d<1.4)continue
          const z=position.getZ(i),shift=railSlide.getComponent(i,channel)
          if(shift<0)door=Math.min(door,z+shift)
          else if(part.name.endsWith('/ glass')&&z<f.doors[0]-f.doorWidth/2)crew=Math.max(crew,z)
        }
      }
      assert.ok(Number.isFinite(door-crew)&&door-crew>.04,id)
    }
  }
})

test('Red over blue and blue over stainless paint follow the sliding leaves',()=>{
  for(const id of lineOneCars){
    const f=getTrainSpec('K1',id),m=new CoachMesh(false)
    const g=carSpace(f,true)
    sidesAndDoors(m,f,g,true,false)
    const group=m.build(coatings,id)
    const paintAt=(d,z,b)=>{
      const ray=new Raycaster(new Vector3(d*(g.half+1),f.floor+b,z),new Vector3(-d,0,0),0,1.5)
      const {object,face}=ray.intersectObject(group)[0]
      const {color,railSlide}=object.geometry.attributes
      const r=color.getX(face.a),blue=color.getZ(face.a)
      assert.ok(Math.abs(railSlide.getComponent(face.a,d>0?1:0))>.6)
      return r>blue*2?'red':blue>r*2?'blue':'steel'
    }
    for(const d of [-1,1])for(const door of f.doors)for(const sign of [-1,1]){
      const z=door+sign*f.doorWidth/4,modern=id.startsWith('312')
      assert.equal(paintAt(d,z,1.794),modern?'blue':'red',id)
      assert.equal(paintAt(d,z,.636),modern?'red':'blue',id)
      assert.equal(paintAt(d,z,.346),modern?'steel':'blue',id)
    }
  }
})

test('Line 1 tail markers change side or height with the real lamp arrangement',()=>{
  for(const id of lineOneCars){
    const centers=[]
    for(const rear of [false,true]){
      const {group}=cab(id,rear)
      const {position,railFinish,color}=group.getObjectByName(id+' / body').geometry.attributes
      const left=new Box3(),right=new Box3()
      for(let i=0;i<position.count;i++){
        if(railFinish.getZ(i)!==led[2]*32)continue
        assert.ok(color.getX(i)>.95)
        assert.equal(color.getY(i)>.8,!rear)
        const point=new Vector3().fromBufferAttribute(position,i)
        const lamp=point.x>0?right:left
        lamp.expandByPoint(point)
      }
      assert.ok(!left.isEmpty()&&!right.isEmpty(),id)
      const {x,y}=right.getCenter(new Vector3()),other=left.getCenter(new Vector3())
      // Polygonal LED lenses introduce up to 2 mm of rounding at the rim.
      assert.ok(Math.abs(x+other.x)<.002&&Math.abs(y-other.y)<.002,id)
      centers.push([x,y])
    }
    const [[x,y],[tx,ty]]=centers
    if(id==='311047')assert.ok(tx<x-.17&&Math.abs(ty-y)<.01)
    else if(id==='5111')assert.ok(tx>x+.17&&Math.abs(ty-y)<.01)
    else assert.ok(ty<y-.11&&Math.abs(tx-x)<.025)
  }
})

test('Line 1 lower guard, old skirt and exposed 5111 coupler stay distinct',()=>{
  for(const id of lineOneCars){
    const {front}=cab(id,false,true)
    const head=front(.01,.757)
    assert.ok(head.point.z < -10.12,id)
    assert.equal(head.point.z < -10.24,id!=='5111',id)
    for(const d of [-1,1]){
      const edge=front(d*1.17,.396)
      assert.equal(Boolean(edge),!id.startsWith('312'),id)
      assert.ok(front(d*.787,.379),id)
    }
  }
})
