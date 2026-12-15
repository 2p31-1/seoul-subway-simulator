import test from 'node:test'
import assert from 'node:assert/strict'
import {gunzipSync} from 'node:zlib'
import {readFileSync} from 'node:fs'
import {Box3,MeshStandardMaterial} from 'three'
import {SeoulBlocks} from '../src/scene/seoul-facades.ts'
import {dragonCity,ichonEstate,noryangjinMarket,yeoncheonForm} from '../src/scene/seoul-landmarks.ts'

const rows=JSON.parse(gunzipSync(readFileSync('public/data/seoul-buildings.bin')))
const land={ground:()=>20,onTrack:()=>false}
function batch(){
  const material=new MeshStandardMaterial()
  return new SeoulBlocks({stations:[],line:{code:'K1'},track:{han:true}},
    {has:()=>true,material:()=>material})
}

test('Seoul Dragon City has an open sky bridge 110–130 m above grade in both tile ranges',()=>{
  const hotel=rows.filter(([x,z])=>dragonCity(x,z))
  assert.equal(hotel.length,5)
  const bridge=hotel.find(([x,z])=>dragonCity(x,z)==='bridge')
  for(const terrain of [land,undefined]){
    const b=batch()
    b.building(bridge,20,'day',terrain)
    b.finish()
    const bounds=new Box3().setFromObject(b.group)
    assert.ok(Math.abs(bounds.min.y-130)<.01)
    assert.ok(Math.abs(bounds.max.y-150)<.4)
    b.dispose()
  }
})

test('Ichon Daelim stair bays retain the same painted head and base in the distance',()=>{
  const apartments=rows.filter(([x,z])=>ichonEstate(x,z)===0)
  assert.equal(apartments.length,4)
  for(const row of apartments){
    const colors=[]
    for(const terrain of [land,undefined]){
      const b=batch()
      b.building(row,20,'day',terrain)
      b.finish()
      const {sheet,position,color}=b.group.children.find(m=>m.geometry.attributes.sheet).geometry.attributes
      const strips=[]
      for(let i=0;i<sheet.count;i++)if(sheet.getX(i)===1){
        if(position.getY(i)===82)assert.ok(color.getY(i)>color.getX(i))
        if(position.getY(i)<21)assert.ok(color.getX(i)>color.getY(i))
        strips.push(color.getY(i))
      }
      assert.ok(strips.length>0)
      colors.push(strips)
      b.dispose()
    }
    assert.deepEqual(...colors)
  }
})

test('Noryangjin market stays within its OSM block north of the railway by day and night',()=>{
  for(const mode of ['day','night']){
    const b=batch()
    noryangjinMarket(b,20,mode)
    b.finish()
    const {min,max}=new Box3().setFromObject(b.group)
    assert.ok(min.x>-3710&&min.x<-3700&&max.x>-3416&&max.x<-3406)
    assert.ok(min.z>5637&&min.z<5642&&max.z>5735&&max.z<5745)
    assert.ok(min.y<20&&max.y>54&&max.y<56)
    assert.ok(b.group.children.length<=3)
    b.dispose()
  }
})

test('the unlabelled Yeoncheon farm plots have low roofs without overriding mapped heights or uses',()=>{
  const plots=rows.filter(yeoncheonForm)
  assert.equal(plots.length,10)
  const wide=plots.find(([x,z])=>x===8595&&z===-55939)
  assert.equal(yeoncheonForm(wide).spans,4)
  assert.equal(yeoncheonForm([...wide.slice(0,5),28]),undefined)
  assert.equal(yeoncheonForm([...wide.slice(0,5),0,2]),undefined)
  for(const terrain of [land,undefined]){
    const b=batch()
    for(const row of plots)b.building(row,20,'day',terrain)
    b.finish()
    const bounds=new Box3().setFromObject(b.group)
    assert.ok(bounds.max.y<29&&bounds.max.y>26)
    const mesh=b.group.children.find(m=>m.geometry.attributes.sheet)
    const sheets=new Set(mesh.geometry.attributes.sheet.array)
    assert.deepEqual(sheets,new Set([3,5,6]))
    b.dispose()
  }
})
