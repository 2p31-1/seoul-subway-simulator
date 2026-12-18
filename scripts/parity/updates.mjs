// Check that incremental scene bundles draw the same picture as a complete
// bundle of the same moment. The scene host runs in headless Chrome, moves
// the train and changes the settings. The Metal renderer then draws one
// sequence of updates and, from scratch, each snapshot.
//   node scripts/parity/updates.mjs <folder> [case ...] [--port 5411] [--metal-only]
import fs from 'node:fs'
import http from 'node:http'
import path from 'node:path'
import {spawnSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {parseArgs} from 'node:util'
import {loadPoses,selectPoses} from './poses.mjs'
import {openBrowser} from './web.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {imageSize} from '../../native/metal/js/host/node.mjs'

// pose, metres per frame, frames, frame numbers to compare, JavaScript run at a frame
const setting=(key,value)=>`host.prefs.${key}=${JSON.stringify(value)};host.world.updateSettings()`
// The time setting applies to a new trip only. Move the running clock instead.
const later=hours=>`host.sim.environmentStart+=${hours*3600000}`
const cases={
  traffic:{pose:'city-ttukseom-walk',move:0,frames:40,check:[10,40]},
  street:{pose:'city-ttukseom-walk',move:12,frames:60,check:[20,40,60]},
  evening:{pose:'city-street-day',move:3,frames:40,check:[8,20,30,40],
    at:{5:later(3.5),12:later(4.5),24:setting('weather','rain'),34:later(14)}},
  skyline:{pose:'city-skyline-day',move:-30,frames:60,check:[30,60],at:{40:later(10)}},
  rolling:{pose:'city-noryangjin-bus',move:25,frames:60,check:[30,60]}
}
const {values:opt,positionals}=parseArgs({allowPositionals:true,options:{port:{type:'string',default:'5411'},'metal-only':{type:'boolean'}}})
const [out,...names]=positionals
if(!out||names.some(n=>!cases[n])){console.error('updates.mjs <결과 폴더> ['+Object.keys(cases).join(' | ')+']');process.exit(2)}
const folder=path.resolve(out),root=fileURLToPath(new URL('../../',import.meta.url)),shared=root+'public/'
const metal=process.env.METAL_BIN||root+'native/metal/target/release/seoul-metal'
const chosen=names.length?names:Object.keys(cases),poses=await loadPoses()
fs.mkdirSync(folder,{recursive:true})

/** Runs in the page. */
async function record({name,pose,move,frames,check,at={}}){
  // The browser runs out of room for blobs when several snapshots go out whole.
  const put=async(file,buffer)=>{
    for(let i=0;i<buffer.byteLength;i+=1<<24){
      const part=buffer.slice(i,i+(1<<24))
      await (await fetch('/put?'+file,{method:'POST',body:part})).arrayBuffer()
    }
  }
  const wait=ms=>new Promise(r=>setTimeout(r,ms))
  await host.open(pose)
  if(host.error)throw Error(host.error)
  let now=1e6
  const settle=async()=>{
    for(let i=0,quiet=0;i<400&&quiet<4;i++){
      await wait(20);host.render(now)
      quiet=host.pending()||globalThis.hostLoading?.()?0:quiet+1
    }
  }
  // A complete bundle with every pass. host.snapshot() repeats the main one only.
  const snapshot=()=>{
    const {renderer}=host.world,old=renderer.packer,fresh=new old.constructor(renderer)
    Object.assign(fresh,{probeOf:old.probeOf,probeSerial:old.probeSerial,images:old.images,imageSerial:old.imageSerial,programs:old.programs,keys:old.keys})
    renderer.packer=fresh
    try{reflect();host.render(now+=1000);return host.take()}
    finally{old.imageSerial=fresh.imageSerial;renderer.packer=old}
  }
  // The river limits its reflection by performance.now(), not by our clock.
  const reflect=()=>{host.world.rivers.mirroredAt=-Infinity}
  const modes=[]
  await settle()
  await put(name+'.000.scn',host.take())
  const sizes=[]
  for(let i=1;i<=frames;i++){
    if(at[i])(0,eval)(at[i])
    host.sim.position+=move;host.sim.elapsed+=.1;now+=100
    host.render(now)
    await wait(4)
    const id=name+'.'+String(i).padStart(3,'0')
    // Photographs arrive late. Both bundles must see the same ones.
    if(check.includes(i)){now+=1000;await settle();reflect();host.render(now)}
    const update=host.take();sizes.push(update.byteLength)
    await put(id+'.scn',update)
    if(check.includes(i)){await put(id+'.full.scn',snapshot());modes.push(host.world.day)}
  }
  return {sizes,modes,errors:host.errors.map(String)}
}

const browser=await openBrowser()
const types={'.js':'text/javascript','.css':'text/css','.png':'image/png','.jpg':'image/jpeg','.webp':'image/webp','.woff2':'font/woff2'}
const server=http.createServer((request,response)=>{
  const url=new URL(request.url,'http://localhost'),name=decodeURIComponent(url.pathname)
  if(name==='/put'){
    const file=url.search.slice(1)
    if(!/^[\w.-]+$/.test(file))return response.writeHead(400).end()
    request.pipe(fs.createWriteStream(path.join(folder,file),{flags:'a'})).on('finish',()=>response.writeHead(204).end())
    return
  }
  if(name==='/')return response.writeHead(200,{'content-type':'text/html; charset=utf-8'}).end('<!doctype html><html lang="ko"><body></body></html>')
  const file=shared+name.slice(1)
  if(name.includes('..')||!fs.existsSync(file)||!fs.statSync(file).isFile())return response.writeHead(404).end()
  response.writeHead(200,{'content-type':types[path.extname(name)]??'application/octet-stream'}).end(fs.readFileSync(file))
})
// A frame can take longer than the default of five seconds between requests.
server.keepAliveTimeout=600000
try{
  if(!opt['metal-only']){
    const code=root+'.cache/updates-host.js'
    fs.mkdirSync(path.dirname(code),{recursive:true})
    await bundle(code)
    await new Promise(r=>server.listen(+opt.port,'127.0.0.1',r))
    const photographs=Object.fromEntries(fs.readdirSync(shared+'materials').filter(f=>f.endsWith('.hdr')).map(f=>['materials/'+f,imageSize(fs.readFileSync(shared+'materials/'+f))]))
    for(const name of chosen){
      for(const f of fs.readdirSync(folder))if(f.startsWith(name+'.')&&f.endsWith('.scn'))fs.rmSync(path.join(folder,f))
      const [pose]=selectPoses(poses,[cases[name].pose])
      const page=await browser.newPage({deviceScaleFactor:1,locale:'ko-KR',timezoneId:'Asia/Seoul',viewport:{width:pose.size[0],height:pose.size[1]}})
      page.setDefaultTimeout(600000)
      page.on('pageerror',e=>console.error('page',e.message))
      await page.goto('http://127.0.0.1:'+opt.port+'/')
      await page.evaluate(sizes=>{globalThis.native={size:f=>sizes[f]}},photographs)
      await page.addScriptTag({content:fs.readFileSync(code,'utf8')})
      const {sizes,modes,errors}=await page.evaluate(record,{...cases[name],name,pose})
      sizes.sort((a,b)=>a-b)
      console.log(name,'묶음 KB 중앙',Math.round(sizes[sizes.length>>1]/1e3),'최대',Math.round(sizes.at(-1)/1e3),modes.join(),errors.join(' / '))
      await page.close()
    }
  }
  const compare=await (await browser.newContext()).newPage()
  for(const name of chosen){
    const all=fs.readdirSync(folder).filter(f=>f.startsWith(name+'.')&&f.endsWith('.scn')).sort(),png=f=>path.join(folder,f.replace(/scn$/,'png'))
    const updates=all.filter(f=>!f.endsWith('.full.scn')),full=all.filter(f=>f.endsWith('.full.scn'))
    const args=[]
    for(const f of [...updates,...full]){
      args.push('--scene',path.join(folder,f))
      if(full.includes(f)||full.includes(f.replace('.scn','.full.scn')))args.push('--capture',png(f))
    }
    const run=spawnSync(metal,args,{encoding:'utf8',maxBuffer:1e8})
    if(run.status!==0){console.error(name,'Metal 실행 실패',run.stderr.slice(-600));process.exitCode=1;continue}
    const bad=(run.stdout+run.stderr).split('\n').filter(l=>/빠진|웹 장면/.test(l))
    if(bad.length){process.exitCode=1;console.log(name,[...new Set(bad)].join(' / '))}
    for(const f of full){
      const a=png(f.replace('.full','')),b=png(f)
      const r=await compare.evaluate(async files=>{
        const [p,q]=await Promise.all(files.map(async s=>{
          const i=new Image();i.src='data:image/png;base64,'+s;await i.decode()
          const c=new OffscreenCanvas(i.width,i.height),x=c.getContext('2d');x.drawImage(i,0,0)
          return x.getImageData(0,0,i.width,i.height).data
        }))
        let some=0,worst=0
        for(let i=0;i<p.length;i+=4){
          const d=Math.max(Math.abs(p[i]-q[i]),Math.abs(p[i+1]-q[i+1]),Math.abs(p[i+2]-q[i+2]))
          if(d>2)some++
          if(d>worst)worst=d
        }
        return {some:some/p.length*400,worst}
      },[a,b].map(f=>fs.readFileSync(f).toString('base64')))
      if(r.some>.01)process.exitCode=1
      console.log(f.replace('.full.scn','').padEnd(16),`다른 화소 ${r.some.toFixed(3)}%  최대 ${r.worst}`)
    }
  }
}finally{await browser.close();server.close()}
