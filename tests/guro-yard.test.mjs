import test from 'node:test'
import assert from 'node:assert/strict'
import {guroStation,guroLimits,guroLayout,guroPlayer,guroOffsets,guroMappedYard} from '../src/scene/guro-yard.ts'

function course(code,dir,road='local'){
  return {line:{code},dir,track:{han:code==='K1G'?undefined:{road}},
    stations:[{stop:{code:'141'},d:4200+(code==='K1G'?dir*63:0)}]}
}
const runs=[
  ['K1','local',4,2],['K1S','local',3,1],['K1D','local',3,1],
  ['K1','express',8,6],['K1S','express',8,6],['K1G','local',9,5],['K1S','main',11,10]
]
test('stock scenery rails are excluded along the bend without clearing nearby streets or other lines',()=>{
  for(const [x,z] of [[-7665,6335],[-8104,6658],[-8298.41,6802.76],[-8461,6939]]){
    assert.ok(guroMappedYard(course('K1',1),x,z))
    assert.ok(!guroMappedYard(course('K2',1),x,z))
    assert.ok(!guroMappedYard(course('K1',1),x,z+180))
  }
})
test('Guro uses the nine platform faces and two through roads from both directions',()=>{
  for(const [code,road,down,up] of runs)for(const dir of [1,-1]){
    const c=course(code,dir,road),player=(dir>0?down:up)-1
    assert.equal(guroStation(c),4200)
    assert.equal(guroPlayer(c),player)
    for(const t of [-105,0,63,105,145]){
      const p=guroLayout(c,4200+t*dir)
      assert.equal(new Set(p.positions).size,11)
      assert.equal(p.positions[player],0)
      assert.ok(p.gap>3.5)
      p.positions.forEach((x,i)=>assert.ok(Math.abs(dir*x+guroOffsets[player]-guroOffsets[i])<1e-6))
    }
    assert.equal(guroLayout(c,4200+145.01*dir),undefined)
  }
  assert.equal(guroLayout(course('K2',1),4200),undefined)
})

test('Sindorim keeps two island gaps across the six physical roads including the shuttle stop',()=>{
  for(const [code,road] of runs)for(const dir of [1,-1]){
    const c=course(code,dir,road)
    for(const t of [-1190,-1105,-1000,-895]){
      const {positions:p}=guroLayout(c,4200+dir*t)
      assert.equal(new Set(p).size,6)
      const axes=[0,2,4,7,9,10].map(i=>p[i]*dir)
      const gaps=axes.slice(1).map((x,i)=>Math.round((axes[i]-x)*10))
      assert.deepEqual(gaps,[140,41,140,38,38])
      assert.equal(p[4],p[5])
      assert.equal(p[7],p[8])
    }
  }
})

test('the north fan splits only at stream cuts and never reverses track order',()=>{
  for(const [code,road] of runs)for(const dir of [1,-1]){
    const c=course(code,dir,road)
    const cuts=guroLimits(c)
    assert.equal(guroLayout(c,cuts[0]-dir),undefined)
    assert.ok(Math.abs(guroLayout(c,cuts[0]).gap-3.86)<1e-6)
    for(let j=1;j<cuts.length;j++){
      const a=cuts[j-1],z=cuts[j]
      const count=new Set(guroLayout(c,(a+z)/2).positions).size
      for(let i=1;i<80;i++){
        const p=guroLayout(c,a+(z-a)*i/80).positions
        assert.equal(new Set(p).size,count)
        for(let k=1;k<p.length;k++)assert.ok((p[k-1]-p[k])*dir>=0)
      }
    }
  }
})
