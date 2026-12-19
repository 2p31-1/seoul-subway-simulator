// 웹 장면이 쓰는 고친 셰이더의 목록을 모은다. 앱이 실행 중 JavaScript 없이 셰이더를 찾는 데 쓴다.
//   node native/metal/scripts/scene-programs.mjs <programs.json>
// 정한 포즈만 돌므로 빠진 것이 있을 수 있다. 쓰는 쪽은 모르는 hash를 실패로 다뤄야 한다.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {bundle} from '../js/host/build.mjs'
import {load} from '../js/host/node.mjs'

const out=process.argv[2]
if(!out){console.error('scene-programs.mjs <programs.json>');process.exit(2)}
const places=[
  ['K1','용산','drone'],['K1','전곡','drone'],['K1G','광명','passenger'],['K2','강남','cab'],['K2','한양대','front'],['K2','뚝섬','exterior'],
  ['K3','옥수','cab'],['K4','한대앞','cab'],['K4','남태령','cab'],['K5','광화문','front'],['K6','응암','cab'],['K7','자양','drone'],['K8','남위례','front'],
  ['K9','개화','drone'],['Kc','왕십리','drone'],['Kd','사리','cab'],['Ke','운서','cab'],['Kg','강남','passenger'],['Kj','발곡','front'],['Kl','북한산우이','exterior']
]
const scenes=[['12:00','clear'],['18:00','rain'],['22:00','snow'],['12:00','cloudy'],['12:00','fog']]
const file=path.join(fs.mkdtempSync(path.join(os.tmpdir(),'scene-programs-')),'host.js')
await bundle(file)
const box=load(fs.readFileSync(file,'utf8'))
const found=new Map(),failed=[]
const kind=v=>v===null?'null':v.texture!==undefined?'texture':Array.isArray(v)?Array.isArray(v[0])?'array['+v.length+']':'vector['+v.length+']':typeof v
for(const [route,station,view] of places){
  box.pose=JSON.stringify({route,station,view,date:'2026-03-20'})
  await box.evaluate('host.open(JSON.parse(pose))')
  const error=box.evaluate('host.error')
  if(error){failed.push(route+' '+station+': '+error.split('\n')[0]);continue}
  for(const [time,weather] of scenes){
    box.change=JSON.stringify({time,weather})
    box.evaluate(`(()=>{const c=JSON.parse(change),[h,m]=c.time.split(':').map(Number);Object.assign(host.prefs,c)
      host.sim.environmentStart=Date.UTC(2026,2,20,h-9,m)-host.sim.elapsed*1000;host.world.updateSettings();host.world.core=-999;host.world.render()})()`)
    const bytes=Buffer.from(box.evaluate('host.resync()')),json=JSON.parse(bytes.toString('utf8',16,16+bytes.readUInt32LE(4)))
    const source=new Map(json.program.map(p=>[p.id,p]))
    for(const m of json.material){
      if(m.program===null)continue
      const p=source.get(m.program)
      let e=found.get(m.hash)
      if(!e)found.set(m.hash,e={hash:m.hash,vertex:p.vertex,fragment:p.fragment,materials:[]})
      const variant={key:m.key,type:m.type,name:m.name,defines:m.defines}
      if(!e.materials.some(v=>JSON.stringify({...v,uniforms:0,seen:0})===JSON.stringify({...variant,uniforms:0,seen:0})))e.materials.push({...variant,
        uniforms:Object.fromEntries(Object.entries(m.uniforms).map(([k,v])=>[k,{kind:kind(v),first:v?.texture!==undefined?null:v}])),seen:[route,station,time,weather].join(' ')})
    }
  }
  console.log(route,station,view,'누적',found.size)
}
// 이식 코드는 key로 원문을 고른다. 같은 종류의 재질에서 key가 같은데 원문이 다르면 key만으로는 고를 수 없다.
const sources=new Map()
for(const p of found.values())for(const m of p.materials){const k=m.type+' '+m.key;sources.set(k,(sources.get(k)??new Set()).add(p.hash))}
for(const [key,hashes] of sources)if(hashes.size>1)console.warn('경고: key 하나에 원문',hashes.size,'개',key,[...hashes].join(' '))
const list=[...found.values()].sort((a,b)=>a.hash<b.hash?-1:1)
fs.writeFileSync(out,JSON.stringify(list,null,1))
console.log('프로그램',list.length,'재질 변형',list.reduce((n,p)=>n+p.materials.length,0),'실패',failed.length,failed.join(' / '))
process.exitCode=failed.length?1:0
