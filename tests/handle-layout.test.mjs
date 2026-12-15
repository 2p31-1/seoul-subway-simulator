import {test} from 'node:test'
import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
import {ShaderLib,Texture,Vector3} from 'three'
import {getTrainSpec,lineOneCars,rearNumber} from '../src/train/fleet.ts'
import {CoachMesh,led,light} from '../src/train/geometry.ts'
import {handleAngle,handleLayout} from '../src/train/handle-layout.ts'
import {makeCoatings} from '../src/train/coatings.ts'
import {stock} from '../src/seoul/stock.ts'

const hooks=registerHooks({resolve(specifier,context,next){
  const local=context.parentURL?.endsWith('.ts')&&/^\.\.?\/[^.]+$/.test(specifier)
  return next(local?specifier+'.ts':specifier,context)
}})
const {rotaryHandle,rotaryPosition}=await import('../src/train/cab.ts')
const {nose}=await import('../src/train/nose.ts')
const {openEnd,automatedEnd}=await import('../src/train/automated.ts')
const {carSpace}=await import('../src/train/shell.ts')
hooks.deregister()

test('the selected formation controls both cabs on each branch',()=>{
  for(const route of ['K1','K1X','K1G']){
    assert.equal(handleLayout(route),'single')
    for(const car of lineOneCars){
      const f=getTrainSpec(route,car)
      const type=['5111','311047'].includes(car)?'twin':'single'
      for(const id of [f.number,rearNumber(f)])assert.equal(handleLayout(route,id),type)
    }
  }
  assert.equal(handleLayout('Kd'),'twin')
  for(const [code,early,late] of [
    ['K1','311082','311083'],['Kc','321014','321015'],['Kd','351028','351029']
  ]){
    assert.equal(handleLayout(code,early),'twin')
    assert.equal(handleLayout(code,late),'single')
  }
  for(const code of ['Kc','Ke','KeX','K2','K2D','K3','K4','K5','K6','K7','K8','K9','G']){
    assert.equal(handleLayout(code,getTrainSpec(code).number),'single')
    assert.equal(handleLayout(code,'311047'),'single')
  }
})

test('positive power brings the grip toward the driver and twin brakes return power to neutral',()=>{
  const x=new Vector3(1,0,0),y=new Vector3(0,1,0)
  const single=new Vector3(0,.154,0)
  const traction=new Vector3(.182,.021,.03)
  const brake=new Vector3(.148,.01,0)
  const z=(point,n)=>point.clone().applyAxisAngle(point===single?x:y,
    handleAngle(point===single?'single':'twin',n,point===brake)).z
  for(let i=-8;i<=5;i++){
    assert.ok(z(single,i)>z(single,i-1))
    if(i>0){
      assert.ok(z(traction,i)>z(traction,i-1))
      assert.equal(z(brake,i),z(brake,0))
    }else{
      assert.equal(z(traction,i-1),z(traction,0))
      assert.ok(z(brake,i)<z(brake,i-1))
    }
  }
  assert.equal(z(traction,12),z(traction,5))
  assert.equal(z(brake,-12),z(brake,-9))
})

test('separate rotary meshes clear the desk and never meet, including emergency',()=>{
  for(const [line,id] of [['K1','5111'],['K1','311047'],['Kd','351017']]){
    const spec=getTrainSpec(line,id)
    const ends=[]
    for(const brake of [false,true]){
      const m=new CoachMesh()
      rotaryHandle(m,brake)
      const part=m.build({},'lever').children[0]
      const pivot=rotaryPosition(spec,brake)
      const p=part.geometry.getAttribute('position')
      let lo=Infinity,hi=-Infinity
      for(let n=-9;n<=5;n++){
        const point=new Vector3(),axis=new Vector3(0,1,0)
        for(let i=0;i<p.count;i++){
          point.fromBufferAttribute(p,i).applyAxisAngle(axis,handleAngle('twin',n,brake)).add(pivot)
          assert.ok(point.y>spec.floor+.73)
          assert.ok(point.z>-spec.length/2+.72)
          lo=Math.min(point.x,lo)
          hi=Math.max(point.x,hi)
        }
      }
      ends.push([lo,hi])
      part.geometry.dispose()
    }
    assert.ok(ends[0][1]<ends[1][0])
  }
})

test('every Seoul lead face has switchable lights, without tagging marker lights or interior lamps',()=>{
  const routes=[...Object.keys(stock),'KeX',...lineOneCars.map(n=>'K1:'+n)]
  for(const key of routes){
    const [code,id]=key.split(':'),f=getTrainSpec(code,id),g=carSpace(f,true)
    const m=new CoachMesh(false,true)
    m.frontLamps(()=>openEnd(code)?automatedEnd(m,f,g,false):nose(m,f,g,false))
    const finish=m.build({},'front').children[0].geometry.getAttribute('railFinish')
    assert.ok(finish.array.some((v,i)=>i%4===3&&v===14),key)
  }
  const m=new CoachMesh()
  const lens=(f,c)=>m.box(f,c,[0,0,0],[1,1,1])
  lens(light,0xffffff)
  m.frontLamps(()=>{lens(led,0xff1b08);lens(light,0xff4315)})
  lens(led,0xffffee)
  const finish=m.build({},'markers').children[0].geometry.getAttribute('railFinish')
  for(let i=0;i<finish.count;i++)assert.notEqual(finish.getW(i),14)
})

test('beam and glow use one switch pair per train without material rebuilds',()=>{
  const train=()=>makeCoatings(getTrainSpec('K1'),new Texture(),new Texture())
  const a=train(),b=train()
  const channels=['body','glass'].map(key=>{
    const shader={...ShaderLib.standard,uniforms:{}}
    a.coatings[key].onBeforeCompile(shader)
    return shader.uniforms.railHeadlamps.value
  })
  for(const [beam,fog] of [[0,0],[0,1],[1,1],[1,0]]){
    a.headlamps.set(beam,fog)
    for(const channel of channels)assert.deepEqual(channel.toArray(),[beam,fog])
    assert.deepEqual(b.headlamps.toArray(),[1,0])
  }
  a.dispose()
  b.dispose()
})
