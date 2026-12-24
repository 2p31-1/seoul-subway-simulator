import {test} from 'node:test'
import assert from 'node:assert/strict'
import * as T from 'three'
import entries from '../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import {escalatorWell,lintel,stairwell,stairwellMaterials,throughWell,well,wellTint} from '../src/scene/stairwell.ts'
import {subwayEntrances} from '../src/scene/subway-entrances.ts'
import {random} from '../src/scene/geometry.ts'

const slope=well.rise/well.run
// Air below the panel, written as a solid and not as planes.
function open(p,w,l){
  if(Math.abs(p.x)>w/2||p.z>well.end+well.landing)return false
  if(p.y<(p.z<0?0:-Math.min(well.steps,Math.floor(p.z/well.run)+1)*well.rise))return false
  return p.z<l||p.y<Math.max(-lintel(l)-(p.z-l)*slope,well.head-well.depth)
}

test('a line of sight through the panel ends where the stairwell does',()=>{
  const rng=random(71),seen=new Map()
  for(let k=0;k<3000;k++){
    const w=1.8+rng()*3.6,l=2.4+rng()*4.2
    const o=new T.Vector3((rng()-.5)*w*.98,0,l*(.01+rng()*.98)),a=rng()*Math.PI*2
    const d=new T.Vector3(Math.cos(a),-.04-rng()*1.6,Math.sin(a)).normalize()
    const {t,part}=throughWell(o,d,w,l)
    seen.set(part,(seen.get(part)??0)+1)
    const p=new T.Vector3()
    let q=.0005
    while(q<60&&open(p.copy(o).addScaledVector(d,q),w,l))q+=.002
    assert.ok(Math.abs(t-q)<.012,part+' '+t+' '+q+' '+[w,l,...o,...d])
  }
  for(const part of ['wall','tread','riser','landing','end','lintel','ceiling'])assert.ok(seen.get(part)>5,part+' '+seen.get(part))
})

test('people have headroom under the lintel of every mapped mouth',()=>{
  for(const e of entries){
    if(e.roof==='wall'||e.above)continue
    const l=e.length-.96
    assert.ok(l>2,e.station+' '+l)
    // Short mouths are mapped too tight for stairs of this slope.
    if(l>4.5)assert.ok(l*slope-lintel(l)>=2.05,e.station+' '+l)
  }
})

test('each open entrance has one panel between its walls and none under a building',()=>{
  const panels=[]
  const batch={kit:{has:()=>true},ownSign(){},rod(){},quad(){},
    block(key,x,y,z,w,h,l,color){if(key===stairwell||key===escalatorWell)panels.push({key,x,z,w,l,y:y+h/2,color})}}
  for(const key of new Set(entries.map(e=>Math.floor(e.x/176)+','+Math.floor(e.z/176))))subwayEntrances(batch,{ground:()=>0,onTrack:()=>false},key)
  assert.equal(panels.filter(p=>p.key===stairwell).length,entries.filter(e=>e.roof!=='wall'&&!e.above).length)
  assert.ok(panels.some(p=>p.key===escalatorWell))
  for(const p of panels)assert.ok(p.w>1&&p.l>1.2&&p.y>0,p.key+' '+p.w+' '+p.l)
  assert.equal(new Set(panels.map(p=>p.color)).size>8,true)
  assert.notEqual(wellTint('백석','tile'),wellTint('이름 없음','tile'))
})

test('the two materials rewrite the shader where they expect to',()=>{
  const made={},kit={has:k=>k in made,set(k,m){made[k]=m}}
  stairwellMaterials(kit)
  for(const key of [stairwell,escalatorWell]){
    const shader={uniforms:{},vertexShader:T.ShaderLib.standard.vertexShader,fragmentShader:T.ShaderLib.standard.fragmentShader}
    made[key].onBeforeCompile(shader)
    assert.match(shader.vertexShader,/vWellRay=\(modelViewMatrix/)
    assert.match(shader.fragmentShader,/totalEmissiveRadiance\+=wellGlow/)
    assert.doesNotMatch(shader.fragmentShader,/NaN|undefined/)
  }
  assert.notEqual(made[stairwell].customProgramCacheKey(),made[escalatorWell].customProgramCacheKey())
})
