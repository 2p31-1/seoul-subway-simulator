import {test} from 'node:test'
import assert from 'node:assert/strict'
import {registerHooks} from 'node:module'
import {getTrainSpec} from '../src/train/fleet.ts'
import {CoachMesh,window,light} from '../src/train/geometry.ts'

const hooks=registerHooks({resolve(path,context,next){
  return next(context.parentURL?.endsWith('.ts')&&/^\.\.?\/[^.]+$/.test(path)?path+'.ts':path,context)
}})
const {carSpace,sidesAndDoors}=await import('../src/train/shell.ts')
const {automatedEnd}=await import('../src/train/automated.ts')
const {placard}=await import('../src/train/printing.ts')
hooks.deregister()

// Count actual glass openings. Decals on an opaque wall do not count.
function sidePanes(code,rear,distant){
  const f=getTrainSpec(code),g=carSpace(f,true)
  const m=new CoachMesh(!distant,distant,rear),panes=[]
  m.round=(finish,color,surface,z,y,w,h)=>{
    if(finish!==window)return
    const x=surface(z,y)[0]
    if(x<0)return
    const [left,right]=m.slide
    assert.equal(rear?right:left,0)
    panes.push({z,y,w,h,move:left+right})
  }
  sidesAndDoors(m,f,g,true,rear)
  return panes
}

test('VAL 208, EverLine 105 and Sillim have independent sliding leaves and fixed glazing',()=>{
  for(const [code,doors,fixed] of [['Kj',3,4],['KjD',3,4],['Kk',2,5],['Kn',2,2]]){
    for(const rear of [false,true])for(const distant of [false,true]){
      const panes=sidePanes(code,rear,distant)
      const moving=panes.filter(p=>p.move),stationary=panes.filter(p=>!p.move)
      assert.equal(moving.length,doors*2,code)
      assert.equal(stationary.length,fixed,code)
      for(const leaf of moving)for(const pane of stationary){
        assert.ok(Math.abs(leaf.z+leaf.move-pane.z)>(leaf.w+pane.w)/2,code+' door covers a window')
      }
      if(code==='Kk'){
        assert.deepEqual(getTrainSpec(code).doors,[-4.32,4.32])
        assert.equal(stationary.filter(p=>Math.abs(p.z)<3).length,3)
      }
    }
  }
})

test('light rail photographs match the printed ends and mirrored EverLine rear face',()=>{
  for(const [code,number,rearKey] of [['Kj','A10','service'],['Kk','105','number'],['Kn','SL308','tailNumber']]){
    const f=getTrainSpec(code)
    assert.equal(f.number,number)
    for(const trailing of [false,true]){
      const m=new CoachMesh(),mirror=code==='Kk'&&trailing
      const plates=[],lights=[]
      const card=m.card.bind(m),rod=m.rod.bind(m)
      m.card=(finish,rect,...points)=>{plates.push(rect);card(finish,rect,...points)}
      m.rod=(finish,color,from,...args)=>{
        if(finish===light)lights.push(from)
        rod(finish,color,from,...args)
      }
      automatedEnd(m,f,carSpace(f,true),trailing,mirror)
      const [u,v]=placard[trailing?rearKey:'number']
      assert.ok(plates.some(rect=>rect[0]===u&&rect[1]===v),code)
      if(code==='Kk'){
        assert.equal(lights.length,2)
        for(const [x,,z] of lights){
          assert.equal(Math.sign(z),trailing?1:-1)
          assert.ok(trailing?Math.abs(x)>1.1:Math.abs(x)<1)
        }
      }
      for(const {geometry} of m.build({},code).children){
        const p=geometry.getAttribute('position')
        for(let i=0;i<p.count;i++){
          assert.ok(Math.abs(p.getX(i))<f.width/2+.02&&p.getY(i)>0&&p.getY(i)<=f.height+.01)
          assert.ok(Math.abs(p.getZ(i))<f.length/2+.2)
        }
        geometry.dispose()
      }
    }
  }
})
