// 비교 포즈의 웹 장면을 .scn 묶음으로 저장한다. 형식: docs/metal-parity/scn-format.md
//   node native/metal/scripts/scene-dump.mjs cab-k3-oksu [@core ...] [--engine node|chrome] [--plain-fonts] [-o 폴더 또는 파일.scn]
// node는 캔버스 화소 없이 명령만, chrome은 헤드리스 Chrome의 2D 캔버스로 화소까지 담는다.
// --plain-fonts는 이 컴퓨터에 따로 설치한 글꼴(서울남산체, 코레일체 등)이 없는 것처럼 그린다.
import fs from 'node:fs'
import path from 'node:path'
import http from 'node:http'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../../../scripts/parity/poses.mjs'
import {bundle} from '../js/host/build.mjs'
import {imageSize,load,shared} from '../js/host/node.mjs'

const root=fileURLToPath(new URL('../../../',import.meta.url))
const terms=[];let engine='node',out='.',plain=false
for(let i=2;i<process.argv.length;i++){
  const a=process.argv[i]
  if(a==='--engine')engine=process.argv[++i]
  else if(a==='--plain-fonts')plain=true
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

const run=async(p,max=400)=>{
  // 남은 역 작업과 늦게 도착하는 타일까지 끝낸다.
  await host.open(p)
  if(host.error)throw Error(host.error)
  // CCTV와 전광판은 시계를 보고 갱신을 거르므로 걸음마다 시계를 옮긴다.
  let quiet=0,now=performance.now()
  for(let i=0;i<max&&quiet<5;i++){
    await new Promise(r=>setTimeout(r,30))
    host.render(now+=250)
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
    const t=performance.now(),context=load(source,code)
    context.input=JSON.stringify(p)
    const {tally,buffer,errors}=await context.evaluate('('+run+')(JSON.parse(input))')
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
      await page.addScriptTag({content:(plain?'globalThis.plainFonts=true;':'')+source})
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
