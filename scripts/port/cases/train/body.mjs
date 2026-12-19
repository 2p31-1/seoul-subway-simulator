// 차체 전부의 정점과 색인. 양이 많아 묶음마다 정점 수, 색인 수와 CRC-32만 비교한다.
import {crc32} from 'node:zlib'
import {CoachMesh} from '../../../../src/train/geometry.ts'
import {getTrainSpec,metroCar,rearNumber} from '../../../../src/train/fleet.ts'
import {carSpace,sidesAndDoors,roof} from '../../../../src/train/shell.ts'
import {nose} from '../../../../src/train/nose.ts'
import {equipment,pantograph} from '../../../../src/train/equipment.ts'
import {automatedEnd,openEnd} from '../../../../src/train/automated.ts'
import {woojinNumbers} from '../../../../src/train/woojin.ts'
import {makeIntercity} from '../../../../src/train/intercity.ts'
import {sets} from './fleet-list.mjs'
const none={body:{},glass:{},atlas:{},screen:{}}
export function digest(g){
  const a=g.attributes,n=a.position.count,b=Buffer.alloc(n*40)
  for(let i=0;i<n;i++){
    const o=i*40
    for(let k=0;k<3;k++)b.writeFloatLE(a.position.array[i*3+k],o+k*4)
    if(a.uv)for(let k=0;k<2;k++)b.writeFloatLE(a.uv.array[i*2+k],o+12+k*4)
    for(let k=0;k<3;k++)b.writeInt16LE(a.normal.array[i*3+k],o+20+k*2)
    for(let k=0;k<3;k++)b[o+28+k]=a.color.array[i*3+k]
    for(let k=0;k<4;k++)b[o+32+k]=a.railFinish.array[i*4+k]
    if(a.railSlide)for(let k=0;k<2;k++)b.writeInt16LE(a.railSlide.array[i*2+k],o+36+k*2)
  }
  const s=g.boundingSphere
  return [n,g.index.count,crc32(b),crc32(Buffer.from(Uint32Array.from(g.index.array).buffer)),s.center.x,s.center.y,s.center.z,s.radius]
}
function mesh(draw,detailed=false,distant=false,rear=false){
  const m=new CoachMesh(detailed,distant,rear);draw(m)
  const parts=m.build(none,'x').children
  return ['body','glass','atlas','screen'].map(k=>{const p=parts.find(c=>c.name==='x / '+k);return p?digest(p.geometry):null})
}
const cases={}
for(const [code,vehicle] of sets)cases[code+(vehicle??'')]=()=>{
  const f=getTrainSpec(code,vehicle),output={text:[f.code,f.series,f.number],
    spec:[f.count,f.length,f.width,f.height,f.floor,f.gauge,f.wire,f.doorWidth,...f.doors,f.body,f.band,f.accent,f.seat,f.back,f.deck,f.grip],
    rear:rearNumber(f),cars:Array.from({length:f.count},(_,i)=>metroCar(f,i)??null),meshes:{}}
  for(const [mode,detailed,distant] of [['plain',false,false],['detailed',true,false],['distant',false,true]])for(const role of ['lead','coach','rear']){
    const cab=role!=='coach',rear=role==='rear',g=carSpace(f,cab)
    const add=(part,draw)=>{output.meshes[[mode,role,part].join(' ')]=mesh(draw,detailed,distant,rear)}
    add('sides',m=>sidesAndDoors(m,f,g,cab,rear))
    add('roof',m=>roof(m,f,g))
    if(f.code!=='Kp')add('equipment',m=>equipment(m,f,g,cab))
    if(cab)add('face',m=>{
      const draw=()=>openEnd(f.code)?automatedEnd(m,f,g,rear):nose(m,f,g,rear)
      if(role==='lead'&&f.code.startsWith('K'))m.frontLamps(draw)
      else draw()
      if(f.code==='Kk')automatedEnd(m,f,g,true,true)
    })
  }
  if(f.wire)output.meshes.pantograph=mesh(m=>pantograph(m,f))
  if(code==='K5')for(let i=0;i<8;i++)output.meshes['number '+i]=mesh(m=>woojinNumbers(m,f,i))
  return {input:{code,vehicle:vehicle??null},output}
}
for(const kind of ['ktx','sancheon','eum','cheongryong','mugunghwa','itx'])cases[kind]=()=>{
  const {cars,lengths}=makeIntercity(kind)
  return {input:{kind},output:cars.map((c,i)=>{
    const m=c.children[0];c.updateMatrixWorld(true)
    return {length:lengths[i],at:[...m.matrixWorld.elements],shadow:[m.castShadow,m.receiveShadow],program:m.material.customProgramCacheKey(),mesh:digest(m.geometry)}
  })}
}
export default cases
