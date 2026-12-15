import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Group,PlaneGeometry,Vector3} from 'three'
import {CoachMesh} from '../src/train/geometry.ts'
import {fascia,indicatorBank,mountPlane,RouteMonitor} from '../src/train/metro-desk.ts'
import {placard,screen} from '../src/train/printing.ts'

test('each full-size and compact switch has its own live lens and legend, clear of the panel',()=>{
  for(const compact of [false,true]){
    const mesh=new CoachMesh()
    const plate=compact?d=>(u,v)=>[.453+u,.924+v,.616-.402*v+d]:d=>fascia(0,0,0,'lamps',d)
    const cards=new Map()
    mesh.card=(_,key,...points)=>cards.set(key,points)
    indicatorBank(mesh,plate,compact)
    assert.equal(cards.size,12)
    for(let i=0;i<6;i++){
      const lens=cards.get(screen['indicator'+i]),legend=cards.get(placard['switch'+i])
      assert.equal(lens.length,4)
      assert.equal(legend.length,4)
      assert.ok(lens[2][1]>legend[0][1])
      for(const [x,y,z] of lens){
        const [cx,cy]=plate(0)(0,0)
        assert.ok(z>plate(0)(x-cx,y-cy)[2])
        assert.equal(z,lens[0][2])
      }
    }
  }
})

test('rotated timetable geometry faces the driver and its normals follow the paper',()=>{
  for(const [six,two] of [[false,true],[true,false],[false,false]]){
    const g=new PlaneGeometry()
    mountPlane(g,fascia(0,0,0,'sheet',.025,six,two),two?.192:.178,.368)
    const pos=g.getAttribute('position'),normal=g.getAttribute('normal')
    const top=new Vector3().fromBufferAttribute(pos,0)
    const right=new Vector3().fromBufferAttribute(pos,1).sub(top)
    const down=new Vector3().fromBufferAttribute(pos,2).sub(top)
    const eye=new Vector3(0,1.39,1.819).sub(top)
    for(let i=0;i<4;i++){
      const n=new Vector3().fromBufferAttribute(normal,i)
      assert.ok(n.dot(eye)>0)
      assert.ok(Math.abs(n.dot(right))<1e-6)
      assert.ok(Math.abs(n.dot(down))<1e-6)
    }
    g.dispose()
  }
})

test('paper responds to lighting while LCD remains backlit and both release their shared texture',()=>{
  const group=new Group()
  const old=globalThis.document
  globalThis.document={createElement:()=>({})}
  try{
    const monitor=new RouteMonitor(group,0,0,0,false,true)
    const [lcd,card]=group.children.map(m=>m.material)
    assert.ok(lcd.isMeshBasicMaterial)
    assert.ok(card.isMeshLambertMaterial)
    assert.equal(lcd.map,card.map)
    assert.equal(card.emissiveMap,card.map)
    let released=0
    for(const part of [lcd,card,lcd.map])part.addEventListener('dispose',()=>released++)
    monitor.dispose()
    assert.equal(released,3)
    assert.equal(group.children.length,0)
  }finally{
    if(old===undefined)delete globalThis.document
    else globalThis.document=old
  }
})
