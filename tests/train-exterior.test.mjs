import {test} from 'node:test'
import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,alloy,paint,trim,window} from '../src/train/geometry.ts'

// Some older train components still use Vite's extensionless TS imports.
const hooks=registerHooks({resolve(specifier,context,next){
  const local=context.parentURL?.endsWith('.ts')&&/^\.\.?\/[^.]+$/.test(specifier)
  return next(local?specifier+'.ts':specifier,context)
}})
const {carSpace,sidesAndDoors,painted}=await import('../src/train/shell.ts')
const {hasPhotoModel}=await import('../src/train/photo/index.ts')
hooks.deregister()

const close=(a,b)=>Math.abs(a-b)<1e-6
function inspect(code,cab=true,reverse=false,distant=false){
  const f=getTrainSpec(code),g=carSpace(f,cab),m=new CoachMesh(false,distant)
  const panes=[],sheets=[],bars=[]
  m.round=(finish,color,S,z,y,w,h)=>{
    if(finish===window)panes.push({x:S(z,y)[0],z,y,w,h,slide:m.slide})
  }
  m.sheet=(finish,color,S,z0,y0,z1,y1)=>{
    sheets.push({finish,color,x:S(z0,y0)[0],z0,z1,y0,y1,slide:m.slide})
  }
  m.box=(finish,color,position,size)=>{
    if(finish===trim&&close(size[2],.042)&&close(position[1],f.floor+1.277))bars.push(position)
  }
  sidesAndDoors(m,f,g,cab,reverse)
  assert.deepEqual(m.slide,[0,0])
  return {f,g,panes,sheets,bars}
}

test('both door channels on each new model clear the crew and saloon windows when fully open',()=>{
  for(const code of ['K2','K3','K4','K6','K7','K8','K9','Ka','Kb','Kc','Kd','KeX','Kf','Kg','Kh','Ki','Kl','Km','Ko','Kp']){
    assert.ok(hasPhotoModel(code),code)
    for(const reverse of [false,true]){
      const {f,panes}=inspect(code,true,reverse,true)
      const moving=panes.filter(p=>p.slide.some(Boolean))
      assert.equal(moving.length,f.doors.length*(code==='Ko'?2:4),code)
      for(const p of moving){
        const channel=(reverse?-p.x:p.x)<0?0:1
        assert.equal(p.slide[1-channel],0,code)
        if(code==='Ko'){
          // The single plug leaf clears the entire car side before sliding.
          assert.equal(Math.abs(p.slide[channel]),1)
          assert.ok(Math.abs(p.x)+.082>f.width/2+.025)
          continue
        }
        const opened=p.z+p.slide[channel]
        for(const fixed of panes)if(fixed.x*p.x>0&&!fixed.slide.some(Boolean)){
          assert.ok(Math.abs(opened-fixed.z)>(p.w+fixed.w)/2,code)
        }
      }
    }
  }
})

test('painted Seoul bodies have bare metal door leaves and single glazing where specified',()=>{
  for(const [code,color] of [['K3',0xbab9b3],['K4',0x969c9e]]){
    const {f,sheets,bars}=inspect(code)
    assert.equal(painted(f),paint)
    const steel=sheets.filter(s=>s.slide.some(Boolean)&&s.finish===alloy&&s.color===color)
    assert.ok(steel.length>=4*f.doors.length)
    assert.equal(bars.length,0)
  }
  assert.equal(painted(getTrainSpec('K2')),alloy)
  assert.equal(painted(getTrainSpec('K2D')),paint)
  for(const code of ['K7','K8','K9','Kc','Ki','Ko'])assert.equal(inspect(code).bars.length,0,code)
  for(const code of ['K6','Kd'])assert.equal(inspect(code).bars.length,6,code)
})

test('GTX-A has three plug doors, four central lights and two smaller end windows per side',()=>{
  for(const reverse of [false,true]){
    const {f,panes}=inspect('Ko',false,reverse)
    assert.deepEqual(f.doors,[-6.2,0,6.2])
    assert.equal(f.doorWidth,1.3)
    for(const s of [-1,1]){
      const windows=panes.filter(p=>p.x*s>0&&!p.slide.some(Boolean))
      assert.equal(windows.length,6)
      assert.equal(windows.filter(p=>p.w>1.5).length,4)
      for(const z of f.doors){
        const panel=panes.filter(p=>p.x*s>0&&p.slide.some(Boolean)&&close(p.z,z))
        assert.equal(panel.length,1)
        assert.ok(panel[0].w>.71)
      }
    }
  }
})

test('AREX express keeps six clear saloon windows per side and orange cab doors only on the end car',()=>{
  for(const cab of [false,true]){
    const {panes,sheets}=inspect('KeX',cab)
    for(const side of [-1,1]){
      const windows=panes.filter(p=>p.x*side>0&&Math.abs(p.z)<6)
      assert.equal(windows.length,6)
      assert.ok(windows.every(p=>p.w>1.6&&p.w<1.8&&!p.slide.some(Boolean)))
    }
    const orange=sheets.filter(s=>s.color===0xff8d0c&&s.slide.some(Boolean)&&s.y1-s.y0>.5)
    assert.equal(orange.length>0,cab)
    assert.ok(orange.every(s=>s.z1<0))
  }
})
