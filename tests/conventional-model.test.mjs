import {test} from 'node:test'
import assert from 'node:assert/strict'
import {intercityLengths,makeIntercity} from '../src/train/intercity.ts'
import {getTrainSpec} from '../src/train/fleet.ts'

for(const kind of ['mugunghwa','itx'])test(kind+' has a bounded, reusable mesh per car with cab lamps and lit saloons',()=>{
  const model=makeIntercity(kind),itx=kind==='itx'
  try{
    const lengths=intercityLengths(kind)
    assert.deepEqual(lengths,itx?[24.5,23.5,23.5,23.5,23.5,24.5]:[19.58,...Array(6).fill(23.5)])
    const meshes=model.cars.map(car=>{
      assert.equal(car.children.length,1)
      return car.children[0]
    })
    assert.equal(new Set(meshes.map(m=>m.geometry)).size,3)
    let collectors=0,triangles=0
    for(const [i,{geometry:g}] of meshes.entries()){
      const {min,max}=g.boundingBox
      assert.ok(min.y>=0&&min.y<.05)
      assert.ok(Math.max(max.x,-min.x)<=1.6)
      assert.ok(Math.max(max.z,-min.z)<=lengths[i]/2+.001)
      const wire=getTrainSpec('K1').wire
      assert.ok(max.y<=wire+.001)
      if(Math.abs(max.y-wire)<.001)collectors++
      const finish=g.getAttribute('railFinish'),pos=g.getAttribute('position')
      const lamps=[],windows=[]
      for(let v=0;v<finish.count;v++){
        if(finish.getZ(v)>60)lamps.push(v)
        if(finish.getZ(v)===48&&Math.abs(pos.getX(v))>1.5)windows.push(v)
      }
      assert.equal(!!lamps.length,i===0||itx&&i===meshes.length-1)
      assert.equal(!!windows.length,itx||i!==0)
      assert.ok(lamps.every(v=>pos.getZ(v)<-lengths[i]*.36))
      triangles+=g.index.count/3
    }
    assert.equal(collectors,itx?2:1)
    assert.ok(triangles<11000)
    if(itx){
      assert.equal(meshes[0].geometry,meshes.at(-1).geometry)
      assert.notEqual(meshes[0].material,meshes.at(-1).material)
      assert.equal(meshes.at(-1).rotation.y,Math.PI)
    }else{
      const g=meshes.at(-1).geometry,position=g.getAttribute('position'),color=g.getAttribute('color')
      const sides=new Set()
      for(let i=0;i<position.count;i++)if(position.getZ(i)>11.5&&color.getX(i)>.97&&color.getY(i)<.03)
        sides.add(Math.sign(position.getX(i)))
      assert.deepEqual(sides,new Set([-1,1]))
    }
  }finally{model.dispose()}
})
