import {test} from 'node:test'
import assert from 'node:assert/strict'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,alloy,led,paint} from '../src/train/geometry.ts'
import {decals,face,stripe} from '../src/train/photo/K2.ts'

const routes=[['K2','2017','2917'],['K2S','2058','2358'],['K2D','2045','2545']]

test('Line 2 separates mainline circulation, branch destinations, service numbers and cab numbers',()=>{
  const draw=(line,destination,service,first,second)=>{
    const values=[]
    const c=new Proxy({fillText(s){values.push(s)}},{get:(obj,key)=>obj[key]??(()=>{})})
    decals(c,getTrainSpec(line),destination,service,line,[{code:first,name:destination},{code:second}])
    return values
  }
  for(const [route,lead,rear] of routes){
    const dest=route==='K2'?'당산':route==='K2D'?'까치산':'신설동'
    const labels=draw(route,dest,'3097','237','238')
    assert.ok(labels.includes(lead)&&labels.includes(rear)&&labels.includes('3097'))
    assert.ok(labels.includes(route==='K2'?'내선순환':dest))
  }
  const reverse=draw('K2','시청','2017','201','243')
  assert.ok(reverse.includes('외선순환'))
  assert.equal(reverse.filter(s=>s==='2017').length,1)
})

test('Line 2 front preserves driver sightlines and switches marker lamps at the rear',()=>{
  for(const [route] of routes)for(const rear of [false,true]){
    const f=getTrainSpec(route)
    const g={half:f.width/2,eave:f.height-.251,front:-f.length/2+.48}
    const mesh=new CoachMesh(true,false,rear)
    const lamps=new Set(),positions=[]
    const rod=mesh.rod.bind(mesh)
    mesh.rod=(mat,color,...args)=>{
      if(mat===led){
        lamps.add(color)
        positions.push(Math.abs(args[0][0]))
      }
      return rod(mat,color,...args)
    }
    face(mesh,f,g,rear)
    assert.deepEqual([...lamps],rear?[0xfc1e0d]:[0xfff6dc])
    const center=positions.reduce((a,b)=>a+b,0)/positions.length
    // 245 has outboard white lights, 217 and 258 have outboard markers.
    assert.equal(center>(route==='K2D'?.67:.94),route==='K2D'?!rear:rear)
    const group=mesh.build({},'k2')
    const windscreen=group.getObjectByName('k2 / glass').geometry.boundingBox
    assert.ok(windscreen.min.x<-1&&windscreen.max.x>1)
    assert.ok(windscreen.min.y<2.12&&windscreen.max.y>2.85)
    for(const part of group.children){
      const geometry=part.geometry
      assert.ok(geometry.getAttribute('position').array.every(Number.isFinite))
      assert.ok(geometry.boundingBox.max.y<=f.height+.001)
      geometry.dispose()
    }
  }
})

test('217, 258 and 245 carry the waist stripe onto the leaves and keep the upper stripe fixed',()=>{
  for(const [route] of routes)for(const side of [-1,1]){
    const f=getTrainSpec(route),z=f.doors[1],edge=z-f.doorWidth/2
    function bands(leaf){
      const mesh=new CoachMesh(),sheets=[]
      mesh.sheet=(finish,color,S,z0,y0,z1,y1)=>sheets.push({finish,color,z0,y0,z1,y1})
      stripe(mesh,f,side*(f.width/2-(leaf?.029:0)),leaf?edge+.006:edge-3.42,leaf?z-.008:edge)
      return sheets
    }
    const bay=bands(false),door=bands(true)
    const lower=rows=>rows.filter(s=>s.finish===paint&&s.y1<f.floor+.777).map(({color,y0,y1})=>[color,y0,y1])
    assert.equal(lower(bay).length,route==='K2D'?1:2)
    assert.deepEqual(lower(door),lower(bay))
    assert.ok(bay.some(s=>s.y0>f.floor+1.87&&s.z1>=z+f.doorWidth/2-.001))
    assert.ok(!door.some(s=>s.y1>f.floor+1.87))
    assert.equal(door.some(s=>s.finish===alloy),route==='K2D')
    assert.ok(!bay.some(s=>s.y0<f.floor+.4))
    for(const s of door)if(s.y0<f.floor+1.723&&s.y1>f.floor+.777)
      assert.ok(Math.abs(s.z1-s.z0)<.07,'leave the door glazing clear')
  }
})

test('245 uses red LEDs for both the destination and the service number',()=>{
  const colors=new Map()
  const c=new Proxy({fillText(s){colors.set(s,this.fillStyle)}},{get:(obj,key)=>obj[key]??(()=>{})})
  decals(c,getTrainSpec('K2D'),'까치산','S5668')
  assert.equal(colors.get('까치산'),'#ff4735')
  assert.equal(colors.get('5668'),colors.get('까치산'))
})
