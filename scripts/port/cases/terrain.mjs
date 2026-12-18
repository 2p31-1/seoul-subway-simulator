import fs from 'node:fs'
import zlib from 'node:zlib'
// 강변 물길과 원경 지형의 웹 출력을 기록한다. node scripts/port/cases/terrain.mjs <출력 파일>
// PORT_TERRAIN=<파일> cargo test -p seoul-port --release --test terrain 으로 Rust 이식과 비교한다.
const root=new URL('../../..',import.meta.url).pathname.replace(/\/$/,''),[file]=process.argv.slice(2)
const unzip=n=>{const b=zlib.gunzipSync(fs.readFileSync(root+'/public/data/seoul-'+n+'.bin'));return b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)}
const T=await import(root+'/node_modules/three/build/three.module.js')
const R=await import(root+'/src/scene/riverside.ts'),F=await import(root+'/src/scene/far-land.ts')
const {decodeCover}=await import(root+'/src/seoul/cover.ts')
const hash=a=>{let lo=0x84222325,hi=0xcbf29ce4;for(const x of a){lo=(lo^x)>>>0;const l=lo*0x1b3,n=l>>>0;hi=(Math.imul(hi,0x1b3)+Math.floor(l/4294967296)+(lo<<8))>>>0;lo=n}
  return hi.toString(16).padStart(8,'0')+lo.toString(16).padStart(8,'0')}
const bytes=a=>new Uint8Array(a.buffer,a.byteOffset,a.byteLength)
const bits=x=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,x);return d.getBigUint64(0).toString(16).padStart(16,'0')}
R.setHanWater(unzip('han-water'))
const raw=decodeCover(unzip('cover')),out={cover:{},shore:{},beds:{},tiles:{},wanted:{}}
const cover=R.riverCover({},raw),shore=R.shoreCover(cover)
for(const k in raw){out.cover[k]=hash(cover[k]);out.shore[k]=hash(shore[k])}
const raster=JSON.parse(new TextDecoder().decode(unzip('dem'))),hills=F.decodeHills(unzip('hills'))
globalThis.fetch=async f=>new Response(fs.readFileSync(root+'/public/'+f.replace('./','')))
const ground={ground:(x,z)=>x*.013-z*.007+((x*7+z*3)%97)*.21}
let n=1;const rnd=()=>((n=(Math.imul(n,1664525)+1013904223)|0)>>>0)/4294967296
for(const code of ['K1','Ke']){
  const course={line:{code}},beds=out.beds[code]=[]
  const add=(x,z)=>{const h=rnd()*40-5;beds.push([x,z,h,bits(R.riverBed(course,x,z,h)),bits(R.riverSurface(x,z))])}
  for(const [x0,x1,z0,z1] of [[-16000,18000,-7000,7500],[6900,8500,3500,4500],[5700,7000,-16500,-11600],[-35800,-33300,1300,3200]])
    for(let i=0;i<6000;i++){add(x0+rnd()*(x1-x0),z0+rnd()*(z1-z0));add(Math.round((x0+rnd()*(x1-x0))/32)*32,Math.round((z0+rnd()*(z1-z0))/32)*32)}
  const scene=new T.Scene(),tiles=out.tiles[code]={},wanted=out.wanted[code]=[]
  for(const [x,z] of [[0,0],[5000,4000],[-33000,2000],[-12000,9000],[7000,-30000],[30000,2000]]){
    const all=new F.FarLand(scene,course,ground,raster,cover,new Map());await all.load();all.update(x,z,'day',true)
    for(const m of scene.children){const g=m.geometry,[,k]=m.name.split('land ')
      tiles[k]={positions:hash(bytes(g.attributes.position.array)),normals:hash(bytes(g.attributes.normal.array)),colors:hash(bytes(g.attributes.color.array)),indices:hash(bytes(g.index.array))}}
    all.dispose()
    const some=new F.FarLand(scene,course,ground,raster,cover,{has:k=>{const [i,j]=k.split(',').map(Number);return (i+j)%5===0}})
    await some.load();some.update(x,z,'day',true)
    wanted.push([x,z,scene.children.map(m=>m.name.split('land ')[1]).join(' ')]);some.dispose()
  }
}
fs.writeFileSync(file,JSON.stringify(out));console.log(Object.keys(out.tiles.K1).length,'tiles')
