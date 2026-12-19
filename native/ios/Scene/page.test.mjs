// 앱에 넣는 페이지를 브라우저에서 실행한다. 작은 서버가 앱을 대신해 자료를 주고
// 묶음을 받는다. 화면은 투명하고 소리는 나지 않는다.
//   node --test native/ios/Scene/page.test.mjs
// SHOT=<폴더>를 주면 각 단계의 페이지 그림과 받은 묶음(.scn)을 남긴다.
import test from 'node:test'
import assert from 'node:assert/strict'
import http from 'node:http'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {execFileSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {chromium,devices} from 'playwright'

const root=fileURLToPath(new URL('../../../',import.meta.url)),shots=process.env.SHOT
const types={html:'text/html',js:'text/javascript',css:'text/css',json:'application/json',wasm:'application/wasm',woff2:'font/woff2',webp:'image/webp'}
// 묶음 머리 전체를 모으면 커서 검사할 값만 남긴다.
const summary=b=>{
  const {full,seq,draw,pass,image,state}=JSON.parse(b.toString('utf8',16,16+b.readUInt32LE(4)))
  return {full,seq,draws:draw.length,last:pass.at(-1)?.name,pixels:image.filter(i=>i.kind==='canvas'&&i.pixels).length,
    skies:image.filter(i=>i.path?.endsWith('.hdr')).length,state,bytes:b.length}
}

async function serve(t,answer=()=>200){
  const folder=fs.mkdtempSync(path.join(os.tmpdir(),'ios-page-'))
  execFileSync('node',[root+'native/ios/Scene/build.mjs',folder],{cwd:root})
  const app={packets:[],trips:[],log:[]}
  const server=http.createServer((request,reply)=>{
    const name=decodeURIComponent(new URL(request.url,'http://x').pathname).slice(1)||'index.html'
    if(request.method==='POST'){
      const parts=[]
      request.on('data',b=>parts.push(b)).on('end',()=>{
        const body=Buffer.concat(parts),kind=name.split('/')[0]
        let status=200
        if(kind==='packet'){
          status=answer(app.packets.length)
          app.packets.push(summary(body))
          if(shots&&app.packets.length<8)fs.writeFileSync(`${shots}/${String(app.packets.length-1).padStart(4,'0')}.scn`,body)
        }else if(kind==='trip')app.trips.push(body.toString())
        else if(kind==='log'){app.log.push(body.toString());if(shots)console.log(body.toString())}
        reply.writeHead(status).end()
      })
      return
    }
    const file=[folder+'/'+name,root+'public/'+name].find(f=>fs.existsSync(f))
    if(!file)return reply.writeHead(404).end()
    reply.writeHead(200,{'content-type':types[name.split('.').at(-1)]??'application/octet-stream'})
    fs.createReadStream(file).pipe(reply)
  }).listen(+(process.env.PORT??5423),'127.0.0.1')
  app.url=`http://127.0.0.1:${process.env.PORT??5423}/`
  app.close=()=>{server.closeAllConnections();server.close();fs.rmSync(folder,{recursive:true})}
  t.after(app.close)
  return app
}
async function open(t,app,query=''){
  const browser=await chromium.launch({channel:'chrome',args:['--mute-audio']})
  t.after(()=>browser.close())
  const page=await browser.newPage({...devices['iPhone 13'],reducedMotion:'reduce'})
  await page.addInitScript('globalThis.seoulMuted=true')
  page.setDefaultTimeout(60000)
  await page.goto(app.url+query)
  const shot=async name=>{if(shots)await page.screenshot({path:`${shots}/${name}.png`,omitBackground:true})}
  const until=async(what,check,ms=120000)=>{
    for(const end=Date.now()+ms;!await check();await new Promise(r=>setTimeout(r,50)))
      if(Date.now()>end){await shot('stuck');throw Error([what,JSON.stringify(app.packets.at(-1)?.state),app.packets.length,...app.log].join('\n'))}
  }
  return {page,until,shot}
}

test('시작 화면에서 출발해 묶음을 보내고 돌아온다',{timeout:300000},async t=>{
  // 세 번째 묶음을 쓰지 못했다고 답하면 전체 장면이 다시 와야 한다.
  const app=await serve(t,n=>n===2?500:200),{page,until,shot}=await open(t,app,'?route=K3&station=%EC%98%A5%EC%88%98&dir=1')
  await page.locator('#drive').waitFor()
  assert.equal(await page.locator('#install-help').count(),0)
  assert.match(await page.locator('#station option:checked').textContent(),/옥수/)
  await shot('select')
  await page.locator('#drive').tap()
  await until('첫 묶음',()=>app.packets.length>6)
  await shot('drive')
  const [first,second]=app.packets
  assert.ok(first.full&&first.draws>300&&first.last==='main')
  assert.ok(!second.full&&second.seq===1)
  assert.equal(app.packets.filter(p=>p.full).length,2)
  assert.equal(first.pixels,0)
  assert.ok(first.skies>0)
  assert.deepEqual(app.trips,[new URLSearchParams({route:'K3',station:'옥수',dir:1}).toString()])
  assert.equal(await page.evaluate(()=>getComputedStyle(document.querySelector('#game')).backgroundColor),'rgba(0, 0, 0, 0)')
  // 문을 닫고 부저가 끝나면 레버를 밀어 출발한다.
  // 쉬고 있는 HUD는 누르는 순간 안내가 켜지며 단추가 움직이므로 먼저 깨운다.
  await page.locator('#view').tap({position:{x:200,y:300}})
  await page.waitForTimeout(300)
  await page.locator('#door').tap()
  await until('문 닫힘',()=>app.packets.at(-1).state.phase==='closed')
  await page.waitForTimeout(2500)
  for(let i=0;i<4;i++)await page.locator('#driver [data-act=power]').tap({force:true})
  await until('출발',()=>app.packets.at(-1).state.speed>2)
  await shot('run')
  await page.locator('[data-sheet=menu]').tap()
  await page.locator('#sheet-menu [data-act=pause]').tap()
  await page.waitForTimeout(300)
  // WebKit은 회전할 때 마지막 크기에서 resize를 보내지 않는다. 일시정지 중에도 새 그림이 나와야 한다.
  const shape=()=>page.evaluate(()=>{
    const {renderer,camera}=host.world,view=document.querySelector('#view')
    return [renderer.size[0]/renderer.size[1],camera.aspect].every(v=>Math.abs(v*view.clientHeight/view.clientWidth-1)<.01)
  })
  assert.ok(await shape())
  const turned=app.packets.length
  await page.evaluate(()=>{document.querySelector('#view').style.height='300px'})
  await until('바뀐 크기',async()=>await shape()&&app.packets.length>turned,10000)
  await page.evaluate(()=>{document.querySelector('#view').style.height=''})
  await until('돌아온 크기',shape,10000)
  await page.waitForTimeout(300)
  const still=app.packets.length
  await page.waitForTimeout(500)
  assert.ok(app.packets.length-still<3)
  await page.locator('#pause-layer [data-act=exit]').tap()
  await page.locator('#drive').waitFor()
  assert.equal(await page.evaluate(()=>document.documentElement.className),'')
  assert.deepEqual(app.log.filter(l=>l.startsWith('error')),[])
})
test('비교 포즈 하나를 연다',{timeout:300000},async t=>{
  const app=await serve(t),{until}=await open(t,app,'?pose='+encodeURIComponent('{"route":"K3","station":"옥수"}'))
  await until('묶음',()=>app.packets.length>3)
  assert.ok(app.packets[0].full&&app.packets[0].draws>300)
  assert.deepEqual(app.log.filter(l=>l.startsWith('error')),[])
})
