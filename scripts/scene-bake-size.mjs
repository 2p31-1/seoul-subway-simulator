// 장면을 미리 구워 배포할 때의 용량을 잰다. 열차를 일정 간격으로 옮기며 바뀐 레코드만 받고,
// 같은 배열은 한 번만 센 뒤 배열 종류에 맞는 순서로 바꿔 zstd로 압축한다. 파일은 남기지 않는다.
//   node scripts/scene-bake-size.mjs [계통 ...] [--both] [--step 30] [--json 결과.json]
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import crypto from 'node:crypto'
import {fileURLToPath} from 'node:url'
import {bundle} from '../native/metal/js/host/build.mjs'
import {load} from '../native/metal/js/host/node.mjs'

const root=fileURLToPath(new URL('..',import.meta.url)),code=path.join(root,'.cache','scene-host.js')
const names=[];let both=false,step=30,json
for(let i=2;i<process.argv.length;i++){
  const a=process.argv[i]
  if(a==='--both')both=true
  else if(a==='--step')step=+process.argv[++i]
  else if(a==='--json')json=process.argv[++i]
  else names.push(a)
}
const squeeze=b=>zlib.zstdCompressSync(b,{params:{[zlib.constants.ZSTD_c_compressionLevel]:12}}).length
// 4바이트 값을 자리별로 모으면 부호와 지수가 이어져 잘 줄어든다.
function planes(b,width=4){
  const n=Math.floor(b.length/width),out=Buffer.alloc(b.length)
  for(let j=0;j<width;j++)for(let i=0;i<n;i++)out[j*n+i]=b[i*width+j]
  b.copy(out,n*width,n*width)
  return out
}
// 축마다 16비트로 줄인 값. 60 m 칸이면 간격이 약 1 mm다.
function quantize(b,size){
  const a=new Float32Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.length)),n=a.length/size,out=new Uint16Array(a.length)
  for(let j=0;j<size;j++){
    let low=Infinity,high=-Infinity
    for(let i=j;i<a.length;i+=size){if(a[i]<low)low=a[i];if(a[i]>high)high=a[i]}
    const k=high>low?65535/(high-low):0
    for(let i=0;i<n;i++)out[j*n+i]=Math.round((a[i*size+j]-low)*k)
  }
  return Buffer.concat([Buffer.alloc(size*8),planes(Buffer.from(out.buffer),2)])
}

await bundle(code)
const source=fs.readFileSync(code,'utf8'),results=[]
const data=JSON.parse(fs.readFileSync(root+'public/data/seoul.json','utf8'))
const routes=names.length?names:[...Object.keys(data),'K9X']
for(const route of routes)for(const dir of both?[1,-1]:[1]){
  const start=performance.now(),c=load(source)
  c.input=JSON.stringify({route,dir,station:dir===1?0:data[route==='K9X'?'K9':route].stops.length-1})
  await c.evaluate('host.open(JSON.parse(input))')
  if(c.host.error){console.error(route,dir,c.host.error.split('\n')[0]);continue}
  const length=c.host.sim.course.length,seen=new Set(),total={raw:0,unique:0,exact:0,small:0,records:0,first:0}
  const add=(r,bytes,kind)=>{
    if(!r?.bytes)return
    const b=bytes(r),id=crypto.createHash('sha1').update(b).digest('latin1')
    if(seen.has(id))return
    seen.add(id)
    const exact=squeeze(r.type==='f32'||r.type==='u32'?planes(b):b)
    total.unique+=b.length;total.exact+=exact
    total.small+=r.type==='f32'&&['position','normal','uv','matrix','color'].includes(kind)?Math.min(exact,squeeze(quantize(b,r.size))):exact
  }
  for(let d=0,n=0;d<=length;d+=step,n++){
    c.evaluate(`host.sim.position=${d}`)
    for(let i=0;i<100;i++){
      c.evaluate('host.render()')
      await new Promise(r=>setTimeout(r,1))
      if(!c.evaluate('host.pending()'))break
    }
    const packet=Buffer.from(c.evaluate('host.take()')),size=packet.readUInt32LE(4),text=packet.subarray(16,16+size),at=16+size+15&~15
    const j=JSON.parse(text.toString()),bytes=r=>packet.subarray(at+r.at,at+r.at+r.bytes)
    total.raw+=packet.length
    const z=squeeze(text);total.records+=z;total.exact+=z;total.small+=z
    for(const g of j.geometry){
      for(const k in g.attributes)add(g.attributes[k],bytes,k)
      add(g.index,bytes,'index')
      for(const k in g.morph?.attributes??{})for(const a of g.morph.attributes[k])add(a,bytes,'morph')
    }
    for(const g of j.instances){add(g.matrix,bytes,'matrix');add(g.color,bytes,'color');add(g.morph?.weights,bytes,'weights')}
    for(const g of j.image)add(g.pixels,bytes,'pixels')
    if(!n)total.first=packet.length
  }
  const mb=Object.fromEntries(Object.entries(total).map(([k,v])=>[k,+(v/1e6).toFixed(1)]))
  const row={route,dir,km:+(length/1e3).toFixed(1),...mb,perKm:+(total.exact/length/1e3).toFixed(2),seconds:Math.round((performance.now()-start)/1e3)}
  results.push(row);console.log(JSON.stringify(row))
  if(json)fs.writeFileSync(json,JSON.stringify(results,null,1))
}
const sum=k=>results.reduce((s,r)=>s+r[k],0)
console.log(`합계 ${results.length}방향 ${sum('km').toFixed(0)} km: 변경분 ${(sum('raw')/1e3).toFixed(1)} GB, 중복 제거 ${(sum('unique')/1e3).toFixed(1)} GB, 무손실 압축 ${(sum('exact')/1e3).toFixed(2)} GB, 16비트 ${(sum('small')/1e3).toFixed(2)} GB`)
