// 이식한 재질이 이름으로 찾는 셰이더 원문의 표(src/render/web/shaders/programs.json)를 만들고 검사한다.
//   node native/metal/scripts/shader-table.mjs [--check] <자료>...
// 자료는 scene-programs.mjs가 만든 .json이나 웹 장면 묶음 .scn, 또는 그것이 든 폴더다.
// 이미 표에 있는 것은 자료에 없어도 남긴다. --check는 쓰지 않고, 표의 원문이 자료와 다르면 실패한다.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {execFileSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import * as T from 'three'
import {castFinish} from '../../../src/scene/concrete-weathering.ts'
import {floorMirror,mirrorMaterial} from '../../../src/scene/floor-mirror.ts'
import {SeoulLand} from '../../../src/scene/seoul-land.ts'
import {skylineFog} from '../../../src/scene/seoul-landmarks.ts'
import {escalatorWell,stairwell,stairwellMaterials} from '../../../src/scene/stairwell.ts'
import {makeIntercity} from '../../../src/train/intercity.ts'

const here=path.dirname(fileURLToPath(import.meta.url)),table=path.join(here,'../src/render/web/shaders/programs.json')
const args=process.argv.slice(2),check=args.includes('--check'),sources=args.filter(a=>a!=='--check')
if(!sources.length&&check){console.error('--check에는 견줄 자료가 필요합니다.');process.exit(2)}

// 손대지 않은 셰이더와 같은 쪽은 비워 둔다. 앱은 그 자리에 three.js의 원문을 쓴다.
const temporary=fs.mkdtempSync(path.join(os.tmpdir(),'shader-table-'))
execFileSync(process.execPath,[path.join(here,'web-shaders.mjs'),temporary])
const {library}=JSON.parse(fs.readFileSync(path.join(temporary,'web-shaders.json')))
fs.rmSync(temporary,{recursive:true})

// 웹에 이름이 없는 것. 이식한 쪽이 붙인 이름을 원문의 특징으로 알아본다.
const unnamed=[
  ['seoul-terrain',m=>'landUse' in m.uniforms],
  ['seoul-water',m=>'reflectedCity' in m.uniforms],
  ['Oksu paving',m=>m.name==='Oksu paving']
]
// 드물게 보여 장면 자료에 잘 나오지 않는 것은 웹 모듈이 고치는 함수를 바로 부른다.
function* direct(){
  const run=(key,patch,type='MeshStandardMaterial')=>{
    const defines=type==='MeshStandardMaterial'?{STANDARD:''}:{}
    const shader={uniforms:{},defines,vertexShader:library[type].vertex,fragmentShader:library[type].fragment}
    patch(shader)
    return [{type,key,name:key,defines,uniforms:shader.uniforms},{vertex:shader.vertexShader,fragment:shader.fragmentShader}]
  }
  const list=new Map(),kit={set:(key,m)=>list.set(key,m),material:key=>list.get(key),keep:v=>v}
  for(const kind of ['cast-panel','seoul-pier']){castFinish(kit,kind);yield run(kind,list.get(kind).onBeforeCompile)}
  stairwellMaterials({...kit,has:key=>list.has(key)})
  for(const key of [stairwell,escalatorWell])yield run(key,list.get(key).onBeforeCompile)
  mirrorMaterial({...kit,has:key=>list.has(key)})
  yield run('floor-mirror-v1',list.get(floorMirror).onBeforeCompile,'MeshBasicMaterial')
  const express=new Map()
  for(const car of makeIntercity('itx').cars)for(const {material:m} of car.children)express.set(m.customProgramCacheKey(),m.onBeforeCompile)
  for(const [key,patch] of express)yield run(key,patch)
  yield run('seoul-tunnel-cut',new SeoulLand(new T.Scene()).support.onBeforeCompile)
  // 방화대교의 조명 띠만 빛을 받지 않는 재질이다.
  for(const type of ['MeshStandardMaterial','MeshBasicMaterial'])
    yield run('banghwa',s=>{s.fragmentShader=s.fragmentShader.replace('#include <fog_fragment>',skylineFog)},type)
}
const own=/^(src:|shader:[0-9a-f]{8}$)/
function* materials(file){
  if(fs.statSync(file).isDirectory()){for(const f of fs.readdirSync(file).sort())if(/\.(scn|json)$/.test(f))yield* materials(path.join(file,f));return}
  if(file.endsWith('.json')){
    for(const p of JSON.parse(fs.readFileSync(file)))for(const m of p.materials)yield [m,p]
    return
  }
  const bytes=fs.readFileSync(file),json=JSON.parse(bytes.toString('utf8',16,16+bytes.readUInt32LE(4)))
  const programs=new Map(json.program.map(p=>[p.id,p]))
  for(const m of json.material)if(programs.has(m.program))yield [m,programs.get(m.program)]
}

const old=fs.existsSync(table)?JSON.parse(fs.readFileSync(table)):[],made=new Map(old.map(p=>[p.kind+'\n'+p.name,p])),seen=new Map()
let wrong=0
const skipped=new Set()
for(const source of [null,...sources])for(const [m,p] of source?materials(source):direct()){
  let name=m.key.replace(/#[0-9a-f]+$/,'')
  // 날씨 변형은 앱이 원문에 덧붙여 만든다. 구름과 비는 web-shaders.mjs가 뽑는다.
  // 이름을 원문에서 뽑은 재질은 날씨 변형이라는 표시가 이름에 남지 않으므로 변수로 알아본다.
  if(name.includes('-weather-')||own.test(name)&&'precipitation' in m.uniforms||'horizon' in m.uniforms||'dropColor' in m.uniforms)continue
  if(own.test(name)){
    const found=unnamed.find(([,test])=>test(m,p))
    if(!found){skipped.add(m.type+' '+name+' '+m.name);continue}
    name=found[0]
  }else name=name.replace(/^shader:/,'')
  const base=library[m.type],same=side=>base?.[side]===p[side]?null:p[side]
  const entry={name,kind:m.type,defines:m.defines??{},vertex:same('vertex'),fragment:same('fragment')},key=m.type+'\n'+name,text=JSON.stringify(entry)
  if(seen.has(key)){
    if(seen.get(key)!==text){console.error('이름 하나에 원문이 둘입니다:',m.type,name);wrong++}
    continue
  }
  seen.set(key,text)
  if(check&&JSON.stringify(made.get(key))!==text){console.error(made.has(key)?'표와 다릅니다:':'표에 없습니다:',m.type,name);wrong++}
  made.set(key,entry)
}
for(const s of skipped)console.warn('이름을 정하지 못해 뺐습니다:',s)
if(!check){
  const list=[...made.values()].sort((a,b)=>(a.name+a.kind<b.name+b.kind?-1:1))
  fs.writeFileSync(table,JSON.stringify(list,null,1)+'\n')
}
console.log(check?'검사':'표',made.size,'이번 자료에서 본 것',seen.size,'문제',wrong)
process.exitCode=wrong?1:0
