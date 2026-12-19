// Check that the Metal renderer follows a moving scene. The web scene code runs
// for a few seconds and sends one packet per step. At each mark the picture from
// the accumulated packets must equal the picture from a complete snapshot.
// A snapshot has no cab monitor picture. Choose a view outside the cab.
// With --web the shipped WebGL build makes the same steps and its own picture
// is compared instead, at every mark and for any view.
// With --canvas app the accumulated packets carry no canvas pixels. The app then
// draws every canvas from its commands, as it does while running.
// With --native the ported scene of the application makes the steps by itself,
// without JavaScript, and is compared with the shipped WebGL build.
//   node scripts/parity/motion.mjs <folder> <pose id ...> [--act door|run] [--seconds 6] [--marks 4] [--fps 15] [--canvas chrome|app] [--web|--native]
import {createReadStream,existsSync,readdirSync,readFileSync,statSync} from 'node:fs'
import {mkdir,open,readFile,rename,rm,writeFile} from 'node:fs/promises'
import {createServer} from 'node:http'
import {execFile} from 'node:child_process'
import {extname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'
import {parseArgs,promisify} from 'node:util'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {binary} from './metal.mjs'
import {loadPoses,selectPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'

const {values:o,positionals:[out,...ids]}=parseArgs({allowPositionals:true,options:{act:{type:'string',default:'door'},
  seconds:{type:'string',default:'6'},marks:{type:'string',default:'4'},fps:{type:'string',default:'15'},port:{type:'string',default:'0'},canvas:{type:'string',default:'chrome'},web:{type:'boolean'},native:{type:'boolean'}}})
if(!out||!ids.length||!['door','run'].includes(o.act)||!['chrome','app'].includes(o.canvas)){console.error('motion.mjs <결과 폴더> <포즈 id ...> [--act door|run] [--seconds 6] [--marks 4] [--fps 15] [--canvas chrome|app] [--web|--native]');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),folder=resolve(out),run=promisify(execFile)
await mkdir(folder,{recursive:true})
const code=join(folder,'host.js')
await bundle(code)
const links=[...(await readFile(join(root,'src/seoul/main.ts'),'utf8')).matchAll(/import '(@fontsource[^']+)'/g)]
  .map(m=>`<link rel="stylesheet" href="/modules/${m[1].endsWith('.css')?m[1]:m[1]+'/index.css'}">`).join('')
const faces=[...(await readFile(join(root,'src/seoul/style.css'),'utf8')).matchAll(/@font-face\s*\{[^}]*\}/g)].map(m=>m[0]).join('')
const types={'.json':'application/json','.js':'text/javascript','.png':'image/png','.jpg':'image/jpeg','.webp':'image/webp','.css':'text/css','.woff2':'font/woff2'}
// The packer records only the path and the size of a panorama.
const sizes=Object.fromEntries(readdirSync(join(root,'public/materials')).filter(f=>f.endsWith('.hdr')).map(f=>{
  const m=/-Y (\d+) \+X (\d+)/.exec(readFileSync(join(root,'public/materials',f)).toString('latin1',0,512))
  return ['materials/'+f,[+m[2],+m[1]]]
}))
const server=createServer(async(q,r)=>{
  const url=new URL(q.url,'http://localhost'),name=decodeURIComponent(url.pathname)
  if(q.method==='POST'){
    const parts=[];for await(const b of q)parts.push(b)
    const [save,at]=url.search.slice(1).split('&')
    if(!/^[\w.-]+$/.test(save)||!/^\d+$/.test(at)){r.writeHead(400).end();return}
    // Position each piece, so that a repeated one does no harm.
    const f=await open(join(folder,save),at==='0'?'w':'r+')
    try{await f.write(Buffer.concat(parts),0,undefined,+at)}finally{await f.close()}
    r.writeHead(204).end();return
  }
  if(name==='/'){r.writeHead(200,{'content-type':'text/html; charset=utf-8'}).end('<!doctype html><html lang="ko"><meta charset="utf-8">'+links+'<style>'+faces+'</style><body></body>');return}
  const file=name==='/host.js'?code:name.startsWith('/modules/')?join(root,'node_modules',name.slice(9)):join(root,'public',name)
  if(name.includes('..')||!existsSync(file)||!statSync(file).isFile()){r.writeHead(404).end();return}
  r.writeHead(200,{'content-type':types[extname(file)]??'application/octet-stream'});createReadStream(file).pipe(r)
})
server.keepAliveTimeout=0
await new Promise(done=>server.listen(Number(o.port),'127.0.0.1',done))

/** Runs in the page. Returns the names of the packets and the marks. */
async function record({pose,act,seconds,marks,fps,web}){
  // Chrome keeps the body of every request for a while. A few hundred large
  // ones exhaust it, so send pieces, and let it clean up when one fails.
  const save=async(name,data)=>{
    const size=2**24
    for(let at=0;at===0||at<data.byteLength;at+=size)for(let left=5;;left--){
      const part=new Uint8Array(data,at,Math.min(size,data.byteLength-at))
      const r=await fetch('/put?'+name+'&'+at,{method:'POST',body:part}).catch(()=>{})
      if(r?.ok)break
      if(!left)throw Error('저장 실패 '+name)
      await new Promise(done=>setTimeout(done,1000))
    }
  }
  await host.open(pose)
  if(host.error)throw Error(host.error)
  let now=1000,quiet=0
  for(let i=0;i<400&&quiet<4;i++){
    await new Promise(r=>setTimeout(r,30));host.render(now+=250)
    quiet=host.pending()||globalThis.hostLoading?.()?0:quiet+1
  }
  const again=(w,now,ended)=>{
    const old=w.renderer.packer,fresh=new old.constructor(w.renderer)
    for(const k of ['probeOf','probeSerial','images','imageSerial','programs','keys'])fresh[k]=old[k]
    w.renderer.packer=fresh;w.reflectionAt=-1
    w.render(now,ended)
    return host.take()
  }
  const packets=[],shots=[],every=Math.round(seconds*fps/marks),total=every*marks
  const keep=async data=>{const name=pose.id+'-'+String(packets.length).padStart(3,'0')+'.scn';await save(name,data);packets.push(name)}
  await keep(host.take())
  const s=host.sim,walkers=()=>[...host.world.scene.children].filter(m=>m.name==='승강장 승객').reduce((n,m)=>n+m.count,0)
  now=1e7
  if(act==='door')s.useDoor()
  else{s.reverser=1;s.notch=5}
  // The timetable stops at the last station. The game then counts the seconds
  // in which the riders leave the train, and passes them to the scene.
  let ended=0
  for(let i=1;i<=total;i++){
    now+=1000/fps
    s.step(1/fps)
    if(s.phase==='end')ended+=1/fps
    host.world.render(now,ended)
    await keep(host.take())
    if(i%every)continue
    // A station's reflection probe is drawn once, so only a scene without one
    // can be packed again at any time. Otherwise retake the probe at the end.
    if(web){
      shots.push({at:packets.length-1,full:pose.id+'-web-'+i+'.scn',phase:s.phase,doors:s.doors,speed:s.speed,position:s.position,walkers:walkers()})
      continue
    }
    const w=host.world,probe=!!w.scene.environment&&host.packer.probeOf.get(w.scene.environment)?.kind!=='equirect'
    if(probe&&i<total)continue
    const name=pose.id+'-full-'+i+'.scn'
    await save(name,probe?again(w,now,ended):host.snapshot())
    shots.push({probe,at:packets.length-1,full:name,phase:s.phase,doors:s.doors,speed:s.speed,walkers:walkers()})
  }
  return {packets,shots,errors:host.errors}
}

/** The same steps in the shipped WebGL page. captureWeb() arranges the pose and
 * takes one screenshot, so the steps are made at that point. */
async function webFrames(browser,pose,folder,{act,seconds,marks,fps}){
  const files=[],every=Math.round(seconds*fps/marks)
  const stepping={newContext:async options=>{
    const context=await browser.newContext(options),open=context.newPage.bind(context)
    context.newPage=async()=>{
      const page=await open(),shoot=page.screenshot.bind(page)
      page.screenshot=async options=>{
        for(let mark=1;mark<=marks;mark++){
          const state=await page.evaluate(({act,first,last,fps})=>{
            const {sim:s,world:w}=window.__parity
            if(first===1){if(act==='door')s.useDoor();else{s.reverser=1;s.notch=5}}
            for(let i=first;i<=last;i++){
              s.step(1/fps)
              // Same count of seconds after the last stop as in record().
              if(s.phase==='end')window.__ended=(window.__ended??0)+1/fps
              w.render(1e7+i*1000/fps,window.__ended??0)
            }
            return new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r({position:s.position,doors:s.doors}))))
          },{act,first:(mark-1)*every+1,last:mark*every,fps})
          const path=join(folder,`${pose.id}-web-${mark*every}.png`)
          await shoot({path,animations:'disabled'});files.push({path,...state})
        }
        return shoot(options)
      }
      return page
    }
    return context
  }}
  const last=join(folder,pose.id+'-web-last.jpg')
  const {errors}=await captureWeb(stepping,pose,last,(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,''))
  if(errors.length)console.error(pose.id,'웹 오류',errors.join(' / ').slice(0,300))
  await rm(last)
  return files
}

/** The same steps in the application without JavaScript, next to the web pictures. */
async function native(page,pose){
  const base=join(folder,pose.id+'.png'),input=join(folder,pose.id+'.json')
  await writeFile(input,JSON.stringify(pose))
  const {stdout}=await run(binary,['--headless','--mute','--scene',input,'--native','--size',pose.size.join('x'),'--capture',base,
    '--act',o.act,'--seconds',o.seconds,'--marks',o.marks,'--fps',o.fps],{maxBuffer:1e8,timeout:1200000})
  for(const l of new Set(stdout.split('\n').filter(l=>l.startsWith('빠진 그리기'))))console.error(pose.id,l)
  const marks=stdout.split('\n').filter(l=>l.startsWith('mark ')).map(l=>l.split(' ').slice(1))
  const frames=await webFrames(browser,pose,folder,{act:o.act,seconds:+o.seconds,marks:+o.marks,fps:+o.fps})
  for(const [n,[phase,doors,speed,position]] of marks.entries()){
    const read=async f=>(await readFile(f)).toString('base64'),mine=`${base}.${n+1}.png`
    const d=await page.evaluate(difference,{a:await read(frames[n].path),b:await read(mine)})
    await writeFile(join(folder,`${pose.id}-native-${n+1}.jpg`),Buffer.from(d.image,'base64'))
    if(d.over>3)failed++
    const apart=Math.abs(+position-frames[n].position)
    if(apart>1e-6)console.error(pose.id,'열차 위치 차이',apart)
    console.log(`${pose.id.padEnd(26)} ${phase.padEnd(8)} 문 ${(+doors).toFixed(2)} ${(speed*3.6).toFixed(1)} km/h  최대 ${d.worst}  >8 ${d.over.toFixed(3)}%`)
  }
  for(const f of [base,input])await rm(f)
}

/** Remove the canvas pixels from a packet. Spaces keep the offsets valid. */
async function strip(file){
  const b=await readFile(file),n=b.readUInt32LE(4),j=JSON.parse(b.toString('utf8',16,16+n))
  for(const i of j.image)if(i.kind==='canvas')i.pixels=null
  const text=Buffer.from(JSON.stringify(j))
  b.fill(32,16,16+n);text.copy(b,16)
  await writeFile(file,b)
}

/** Largest channel difference of two PNGs, the share above 8/255 and a composite. */
async function difference({a,b}){
  const load=src=>new Promise((ok,no)=>{const i=new Image();i.onload=()=>ok(i);i.onerror=no;i.src='data:image/png;base64,'+src})
  const [A,B]=[await load(a),await load(b)],w=A.width,h=A.height
  const pixels=i=>{const c=new OffscreenCanvas(w,h),x=c.getContext('2d');x.drawImage(i,0,0);return x.getImageData(0,0,w,h).data}
  const p=pixels(A),q=pixels(B);let worst=0,over=0
  for(let i=0;i<p.length;i+=4){
    const d=Math.max(Math.abs(p[i]-q[i]),Math.abs(p[i+1]-q[i+1]),Math.abs(p[i+2]-q[i+2]))
    worst=Math.max(worst,d);if(d>8)over++
  }
  const c=document.createElement('canvas');c.width=w;c.height=h/2
  const x=c.getContext('2d');x.drawImage(A,0,0,w/2,h/2);x.drawImage(B,w/2,0,w/2,h/2)
  return {worst,over:over/(w*h)*100,image:c.toDataURL('image/jpeg',.9).split(',')[1]}
}

const browser=await openBrowser()
let failed=0
try{
  for(const pose of selectPoses(await loadPoses(),ids)){
    const page=await browser.newPage({locale:'ko-KR',timezoneId:'Asia/Seoul'})
    page.setDefaultTimeout(600000)
    page.on('pageerror',e=>console.error('page',e.message))
    await page.goto('http://127.0.0.1:'+server.address().port+'/')
    await page.evaluate(()=>document.fonts.ready)
    await page.evaluate(sizes=>{globalThis.native={size:f=>sizes[f]}},sizes)
    await page.addScriptTag({url:'/host.js'})
    if(o.native){await native(page,pose);await page.close();continue}
    const {packets,shots,errors}=await page.evaluate(record,{pose,act:o.act,seconds:+o.seconds,marks:+o.marks,fps:+o.fps,web:!!o.web})
    const frames=o.web?await webFrames(browser,pose,folder,{act:o.act,seconds:+o.seconds,marks:+o.marks,fps:+o.fps}):[]
    if(errors.length)console.error(pose.id,'장면 오류',errors.join(' / ').slice(0,300))
    const path=name=>join(folder,name),follow=[]
    for(const [i,p] of packets.entries()){
      if(o.canvas==='app')await strip(path(p))
      follow.push('--scene',path(p))
      const mark=shots.find(s=>s.at===i)
      if(mark)follow.push('--capture',path(mark.full+'.follow.png'))
    }
    const size=pose.size.join('x')
    const {stdout}=await run(binary,[...follow.slice(0,2),'--mute','--headless','--size',size,...follow.slice(2)],{maxBuffer:1e8})
    const skipped=new Set(stdout.split('\n').filter(l=>l.startsWith('빠진 그리기')))
    for(const s of skipped)console.error(pose.id,s)
    for(const [n,s] of shots.entries()){
      if(o.web)await rename(frames[n].path,path(s.full+'.png'))
      else await run(binary,['--scene',path(s.full),'--mute','--headless','--size',size,'--capture',path(s.full+'.png')],{maxBuffer:1e8})
      const read=async n=>(await readFile(path(n))).toString('base64')
      const d=await page.evaluate(difference,{a:await read(s.full+'.png'),b:await read(s.full+'.follow.png')})
      await writeFile(path(s.full.replace('.scn','.jpg')),Buffer.from(d.image,'base64'))
      // Doors have moved since the first probe, so its reflections differ a little.
      // WebGL and Metal round thin edges differently, so the web pictures get more room.
      if(d.over>(o.web?3:s.probe?2:.1))failed++
      const apart=o.web?Math.abs(s.position-frames[n].position):0
      if(apart>1e-6)console.error(pose.id,'열차 위치 차이',apart)
      console.log(`${pose.id.padEnd(26)} ${s.phase.padEnd(8)} 문 ${s.doors.toFixed(2)} ${(s.speed*3.6).toFixed(1)} km/h 승강장 승객 ${s.walkers}  최대 ${d.worst}  >8 ${d.over.toFixed(3)}%`)
      for(const f of [...o.web?[]:[s.full],s.full+'.png',s.full+'.follow.png'])await rm(path(f))
    }
    for(const p of packets)await rm(path(p))
    await page.close()
  }
}finally{await browser.close();server.close();await rm(code,{force:true})}
process.exitCode=failed?1:0
