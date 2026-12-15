import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,loop,strap,upholstery} from '../src/train/geometry.ts'
import {korailBench} from '../src/train/korail-seats.ts'
import {seoulSaloon} from '../src/train/seoul-saloon.ts'

function passengerCar(number,detailed=true){
  const spec=getTrainSpec('K1',number),mesh=new CoachMesh(detailed)
  const g={half:spec.width/2,ceiling:spec.floor+2.265,cabBack:-9.734,back:9.784}
  seoulSaloon(mesh,spec,g,false)
  const group=mesh.build({},number),parts={}
  for(const part of group.children)parts[part.name.split(' / ')[1]]=part.geometry
  return {spec,parts}
}

for(const [number,count,pitch] of [['312025',6,.48],['312014',7,.45],['311047',7,.45],['5111',7,.45]]){
  test(number+' bench envelope clears the doors and matches the passenger pitch',()=>{
    const {spec,parts}=passengerCar(number,false)
    assert.deepEqual(korailBench(number),{count,pitch})
    const p=parts.body.attributes.position
    const front=[]
    for(let i=0;i<p.count;i++){
      const x=p.getX(i),z=p.getZ(i),y=p.getY(i)-spec.floor
      if(y<.3||y>.85||x<.88||x>1)continue
      assert.ok(spec.doors.every(d=>Math.abs(d-z)>spec.doorWidth/2))
      // The end plates and uprights overhang the seat pan.
      if(Math.abs(z)<spec.doors[2]&&Math.abs(y-.4675)<.001)front.push(z)
    }
    assert.ok(Math.abs(Math.max(...front)-Math.min(...front)-count*pitch)<.001)
    assert.equal(parts.screen,undefined)
  })
}

test('KORAIL passenger fittings and displays follow the selected vehicle generation',()=>{
  for(const [number,modern] of [['312025',true],['311047',false]]){
    const {spec,parts}=passengerCar(number)
    const {position,railFinish}=parts.body.attributes
    const {pitch,count}=korailBench(number)
    const lastSeatCentre=(count-1)*pitch/2
    const surfaces=new Set(),hooks=new Set(),grips=new Set()
    for(let i=0;i<position.count;i++){
      const f=railFinish.getW(i)
      surfaces.add(f)
      const x=position.getX(i),h=position.getY(i)-spec.floor
      if(x<0)continue
      const z=Math.abs(position.getZ(i))
      if(x>.85&&x<1.35&&h>.81&&h<1.12&&z<spec.doors[2]){
        assert.ok(z>lastSeatCentre+.26,'grab rail must clear seated shoulders')
        assert.ok(z<spec.doors[2]-spec.doorWidth/2,'grab rail must clear door opening')
      }
      if(f!==loop[3])continue
      // The grip and flexible belt share a shader deformation channel.
      if(h>1.91&&railFinish.getX(i)===Math.round(strap[0]*255))hooks.add(position.getZ(i).toFixed(1))
      if(h<1.68&&railFinish.getX(i)===Math.round(loop[0]*255))grips.add(position.getZ(i).toFixed(1))
      assert.ok(h>1.5&&h<1.95)
    }
    assert.equal(surfaces.has(upholstery[3]),!modern)
    assert.ok(hooks.size>40&&grips.size>40)
    // Two overhead housings visible in both directions. The newer car has
    // separate route and advertising panels on each face.
    assert.equal(parts.screen.index.count/6,modern?8:4)
    assert.ok(Object.keys(parts).length<=4)
    assert.ok(parts.body.attributes.position.array.every(Number.isFinite))
  }
})
