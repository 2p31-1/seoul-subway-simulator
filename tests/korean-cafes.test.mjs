import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Batch} from '../src/scene/geometry.ts'
import {CafeFronts} from '../src/scene/korean-cafes.ts'

const land={ground:()=>1,onTrack:()=>false,water:()=>false}
const shop={name:'스타벅스 구로점',kind:'cafe',x:20,z:35,angle:.67,width:7.2,floors:3}

function scene(){
  const b=new Batch({},{has:()=>false})
  const boxes=[],blades=[]
  b.block=(key,x,y,z,w,h,d,colour,yaw)=>boxes.push({key,x,y,z,w,h,d,colour,yaw})
  b.add=(shape,key,matrix)=>blades.push({shape,key,matrix})
  return {b,boxes,blades,fronts:new CafeFronts()}
}

test('cafés align glass, serving windows and double-sided signs within the projected shop depth',()=>{
  for(const [name,kind] of [['스타벅스 구로점','cafe'],['컴포즈커피','cafe'],['빽다방','cafe'],['파리바게뜨','bakery']]){
    const {b,fronts,boxes,blades}=scene()
    const {angle,x,z,width}=shop
    assert.ok(fronts.add(b,{...shop,name,kind},4.76,land,'day'))
    fronts.finish(b)
    const dx=Math.cos(angle),dz=Math.sin(angle)
    const bounds=(px,pz,w,d)=>{
      const u=(px-x)*dx+(pz-z)*dz,v=(pz-z)*dx-(px-x)*dz
      assert.ok(Math.abs(u)+w/2<=width/2+.001)
      assert.ok(v+d/2<1.86&&v-d/2>=-.01)
    }
    assert.ok(boxes.length<60)
    assert.equal(blades.length,1)
    assert.equal(boxes.filter(q=>q.key==='glass').length,3)
    for(const q of boxes){
      assert.ok(q.w>0&&q.h>0&&q.d>0&&q.y+q.h/2<=4.761)
      assert.equal(q.yaw,-angle)
      bounds(q.x,q.z,q.w,q.d)
    }
    const {geometry:g}=b.group.children[0]
    const p=g.getAttribute('position'),uv=g.getAttribute('uv')
    for(let i=0;i<p.count;i++){
      bounds(p.getX(i),p.getZ(i),0,0)
      assert.ok(uv.getX(i)>0&&uv.getX(i)<1&&uv.getY(i)>0&&uv.getY(i)<1)
    }
    assert.ok(g.index.count>=2*24*3)
    fronts.dispose()
  }
})

test('reject low lintels, steep sites and protected corridors without a partial shop',()=>{
  const {fronts,b,boxes}=scene()
  for(const patch of [{onTrack:()=>true},{water:()=>true},{ground:x=>x}]){
    assert.equal(fronts.add(b,shop,6,{...land,...patch},'night'),false)
  }
  assert.equal(fronts.add(b,shop,3,land,'day'),false)
  fronts.finish(b)
  assert.equal(boxes.length,0)
  assert.equal(b.group.children.length,0)
})

test('one atlas per batch preserves Korean names, reuses brands and releases all private GPU resources',()=>{
  const {fronts,b}=scene()
  const labels=[]
  const gradient={addColorStop(){}}
  const ctx=new Proxy({fillText:t=>labels.push(t),createLinearGradient:()=>gradient},{get:(obj,k)=>obj[k]??(()=>{})})
  const old=globalThis.document
  globalThis.document={createElement:()=>({getContext:()=>ctx})}
  try{
    for(const [i,name] of ['스타벅스','투썸플레이스','메가MGC커피','이디야커피','동네 빵집','STARBUCKS'].entries()){
      assert.ok(fronts.add(b,{...shop,x:i*11,name,kind:i===4?'bakery':'cafe'},4.7,land,'night'))
    }
    fronts.finish(b)
    assert.equal(b.group.children.length,1)
    assert.equal(labels.filter(t=>t==='STARBUCKS').length,1)
    for(const text of ['이디야커피','동네 빵집','MGC','A T W O S O M E  P L A C E'])assert.ok(labels.includes(text))
    const {geometry,material}=b.group.children[0]
    assert.equal(material.map.image.width,512)
    assert.equal(material.map.image.height,256+5*64)
    assert.ok(geometry.getAttribute('color').getX(0)>1)
    let disposed=0
    for(const resource of [geometry,material,material.map])resource.addEventListener('dispose',()=>disposed++)
    fronts.dispose();fronts.dispose()
    assert.equal(disposed,3)
    assert.equal(b.group.children.length,0)
  }finally{
    if(old===undefined)delete globalThis.document
    else globalThis.document=old
  }
})
