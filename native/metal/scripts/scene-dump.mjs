// 비교 포즈의 웹 장면을 .scn 묶음으로 저장한다. 형식: docs/metal-parity/scn-format.md
//   node native/metal/scripts/scene-dump.mjs cab-k3-oksu [@core ...] [--engine node|chrome] [-o 폴더 또는 파일.scn]
// node는 캔버스 화소 없이 명령만, chrome은 헤드리스 Chrome의 2D 캔버스로 화소까지 담는다.
import fs from 'node:fs'
import vm from 'node:vm'
import path from 'node:path'
import zlib from 'node:zlib'
import http from 'node:http'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../../../scripts/parity/poses.mjs'
import {bundle} from '../js/host/build.mjs'

const root=fileURLToPath(new URL('../../../',import.meta.url)),shared=root+'public/'
const terms=[];let engine='node',out='.'
for(let i=2;i<process.argv.length;i++){
  const a=process.argv[i]
  if(a==='--engine')engine=process.argv[++i]
  else if(a==='-o')out=process.argv[++i]
  else terms.push(a)
}
if(!['node','chrome'].includes(engine)||!terms.length){console.error('scene-dump.mjs <포즈...> [--engine node|chrome] [-o 출력]');process.exit(2)}
const poses=selectPoses(await loadPoses(),terms).filter(p=>!p.screen)
const code=path.join(root,'.cache','scene-host.js')
fs.mkdirSync(path.dirname(code),{recursive:true})
await bundle(code)
const source=fs.readFileSync(code,'utf8')
const single=out.endsWith('.scn')
if(single&&poses.length>1)throw Error('포즈가 여럿이면 -o에 폴더를 지정하세요.')
fs.mkdirSync(single?path.dirname(path.resolve(out)):out,{recursive:true})

/** 머리 부분만 읽어 그림 크기를 구한다. */
export function imageSize(b){
  if(b.readUInt32BE(0)===0x89504e47)return [b.readUInt32BE(16),b.readUInt32BE(20)]
  if(b.readUInt16BE(0)===0xffd8)for(let i=2;i<b.length;){
    const kind=b[i+1]
    if(kind>=0xc0&&kind<=0xcf&&![0xc4,0xc8,0xcc].includes(kind))return [b.readUInt16BE(i+7),b.readUInt16BE(i+5)]
    i+=2+b.readUInt16BE(i+2)
  }
  if(b.toString('latin1',8,12)==='WEBP'){
    const kind=b.toString('latin1',12,16)
    if(kind==='VP8X')return [1+b.readUIntLE(24,3),1+b.readUIntLE(27,3)]
    if(kind==='VP8 ')return [b.readUInt16LE(26)&0x3fff,b.readUInt16LE(28)&0x3fff]
    if(kind==='VP8L'){const n=b.readUInt32LE(21);return [1+(n&0x3fff),1+(n>>>14&0x3fff)]}
  }
  const hdr=/-Y (\d+) \+X (\d+)/.exec(b.toString('latin1',0,512))
  if(hdr)return [+hdr[2],+hdr[1]]
  throw Error('그림 크기를 알 수 없음')
}
const solid=b=>b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)
const run=async(p,max=400)=>{
  // 남은 역 작업과 늦게 도착하는 타일까지 끝낸다.
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0
  for(let i=0;i<max&&quiet<4;i++){
    await new Promise(r=>setTimeout(r,30))
    host.render()
    quiet=host.pending()||globalThis.hostLoading?.()?0:quiet+1
  }
  const tally=host.tally(),buffer=host.take()
  return {tally,buffer,errors:host.errors}
}
const summary=(p,bytes,tally,errors,ms)=>{
  const n=bytes.readUInt32LE(4),j=JSON.parse(bytes.toString('utf8',16,16+n))
  console.log(JSON.stringify({pose:p.id,mb:+(bytes.length/1e6).toFixed(1),json:+(n/1e6).toFixed(1),...tally,draws:j.draw.length,geometry:j.geometry.length,
    textures:j.texture.length,images:j.image.length,materials:j.material.length,programs:j.program.length,passes:j.pass.map(q=>q.name),errors,ms}))
}
const place=p=>single?out:path.join(out,p.id+'.scn')

if(engine==='node'){
  for(const p of poses){
    const t=performance.now(),box={
      native:{read:f=>{try{return solid(fs.readFileSync(shared+f))}catch{return null}},gunzip:b=>solid(zlib.gunzipSync(Buffer.from(b))),
        text:b=>Buffer.from(b).toString('utf8'),utf8:s=>solid(Buffer.from(s)),size:f=>imageSize(fs.readFileSync(shared+f)),
        now:()=>performance.now(),log:(level,text)=>level!=='log'&&console.error(level,text)},
      performance,setTimeout,clearTimeout,setInterval,clearInterval,queueMicrotask
    }
    // 포즈마다 새 문맥을 써서 앞 장면의 캐시가 섞이지 않게 한다. 배열은 이 문맥의 형식이어야 한다.
    const context=vm.createContext(box)
    for(const name of ['read','gunzip','utf8']){
      const call=box.native[name]
      const copy=vm.runInContext('(n=>new ArrayBuffer(n))',context),bytes=vm.runInContext('(b=>new Uint8Array(b))',context)
      box.native[name]=(...a)=>{const b=call(...a);if(!b)return b;const c=copy(b.byteLength);bytes(c).set(new Uint8Array(b));return c}
    }
    vm.runInContext(source,context,{filename:code})
    box.input=JSON.stringify(p)
    const {tally,buffer,errors}=await vm.runInContext('('+run+')(JSON.parse(input))',context)
    const bytes=Buffer.from(buffer)
    fs.writeFileSync(place(p),bytes)
    summary(p,bytes,tally,errors,Math.round(performance.now()-t))
  }
}else{
  const {openBrowser}=await import('../../../scripts/parity/web.mjs')
  const browser=await openBrowser()
  const types={'.json':'application/json','.js':'text/javascript','.png':'image/png','.jpg':'image/jpeg','.webp':'image/webp','.woff2':'font/woff2','.css':'text/css'}
  // 묶음이 수백 MB라 개발자 도구 연결로는 옮길 수 없다. 로컬 서버가 자료를 주고 결과를 받는다.
  let saved
  const shell='<!doctype html><html lang="ko"><head><meta charset="utf-8">'+fontLinks()+'</head><body></body></html>'
  const server=http.createServer((request,response)=>{
    const name=decodeURIComponent(new URL(request.url,'http://localhost').pathname)
    if(name==='/save'){
      const parts=[]
      request.on('data',d=>parts.push(d)).on('end',()=>{saved=Buffer.concat(parts);response.writeHead(204).end()})
      return
    }
    if(name==='/')return response.writeHead(200,{'content-type':'text/html'}).end(shell)
    const file=name.startsWith('/modules/')?root+'node_modules/'+name.slice(9):shared+name.slice(1)
    if(name.includes('..')||!fs.existsSync(file)||!fs.statSync(file).isFile())return response.writeHead(404).end()
    response.writeHead(200,{'content-type':types[path.extname(name)]??'application/octet-stream'}).end(fs.readFileSync(file))
  })
  await new Promise(r=>server.listen(+(process.env.PORT??5403),'127.0.0.1',r))
  const base='http://127.0.0.1:'+server.address().port+'/'
  try{
    for(const p of poses){
      const t=performance.now(),page=await browser.newPage({deviceScaleFactor:1,locale:'ko-KR',timezoneId:'Asia/Seoul',viewport:{width:p.size[0],height:p.size[1]}})
      page.on('pageerror',e=>console.error('page',e.message))
      page.on('console',m=>m.type()==='error'&&console.error('console',m.text()))
      await page.goto(base)
      await page.evaluate(()=>document.fonts.ready)
      await page.evaluate(sizes=>{globalThis.native={size:f=>sizes[f]}},Object.fromEntries(fs.readdirSync(shared+'materials').filter(f=>f.endsWith('.hdr')).map(f=>['materials/'+f,imageSize(fs.readFileSync(shared+'materials/'+f))])))
      await page.addScriptTag({content:source})
      saved=undefined
      const {tally,errors}=await page.evaluate(async({p,run})=>{
        const {buffer,...rest}=await (0,eval)('('+run+')')(p)
        await fetch('/save',{method:'POST',body:new Blob([buffer])})
        return rest
      },{p,run:String(run)})
      if(!saved)throw Error('브라우저에서 묶음을 받지 못함')
      fs.writeFileSync(place(p),saved)
      summary(p,saved,tally,errors,Math.round(performance.now()-t))
      await page.close()
    }
  }finally{await browser.close();server.close()}
}
function fontLinks(){return globalThis.links??=[...fs.readFileSync(root+'src/seoul/main.ts','utf8').matchAll(/import '(@fontsource[^']+)'/g)].map(m=>
  `<link rel="stylesheet" href="/modules/${m[1].endsWith('.css')?m[1]:m[1]+'/index.css'}">`).join('')+'<style>'+[...fs.readFileSync(root+'src/seoul/style.css','utf8').matchAll(/@font-face\s*\{[^}]*\}/g)].map(m=>m[0]).join('')+'</style>'}
