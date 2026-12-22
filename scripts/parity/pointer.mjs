// Send the same mouse, wheel and trackpad input to the web page in Chrome and
// to a replay of the native game, and compare where the camera looks and what
// lies under the pointer.
//   node scripts/parity/pointer.mjs <folder> [--web-only] [--size 1440x810]
import assert from 'node:assert/strict'
import {execFile} from 'node:child_process'
import {mkdir,writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'
import {parseArgs,promisify} from 'node:util'
import {binary} from './metal.mjs'
import {openBrowser} from './web.mjs'

const {values:o,positionals:[folder]}=parseArgs({allowPositionals:true,options:{'web-only':{type:'boolean'},size:{type:'string',default:'1440x810'}}})
if(!folder){console.error('pointer.mjs <결과 폴더> [--web-only] [--size 1440x810]');process.exit(2)}
const out=resolve(folder),[width,height]=o.size.split('x').map(Number)
const base=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const GRID=12
await mkdir(out,{recursive:true})

const middle=[width*.5,height*.4],[x,y]=middle
const drag=button=>[`move ${x} ${y}`,`press ${button}`,`move ${x+90} ${y+30}`,`release ${button}`,`move ${x+200} ${y}`]
// Each begins with the camera reset. `button` is the view button of the cab.
const cases=view=>[
  ['왼쪽 끌기',drag('left')],
  ['오른쪽 끌기',drag('right')],
  ['가운데 끌기',drag('middle')],
  ['끄는 중 다른 단추',[`move ${x} ${y}`,'press left','press right',`move ${x+40} ${y}`,'release left',`move ${x+90} ${y+30}`,'release right',`move ${x+200} ${y}`]],
  ['두 번 누르기',[`move ${x} ${y}`,'press left',`move ${x+90} ${y}`,'release left','double']],
  ['휠',[`move ${x} ${y}`,'wheel 120']],
  ['휠, 시프트',[`move ${x} ${y}`,'wheel 120 shift']],
  ['확대 동작',[`move ${x} ${y}`,'pinch 1.2','pinch 1.1']],
  ['축소 동작',[`move ${x} ${y}`,'pinch 0.8']],
  ['단추 위의 휠',['move button','wheel 120']],
  ['단추에서 끌기',['move button','press right',`move ${x} ${y}`,'release right']],
  ['시선',[`move ${x} ${y}`,`move ${width*.8} ${height*.3}`]],
  ['시선에서 단추로',[`move ${width*.8} ${height*.3}`,'move button']],
  ['시선에서 누르기',[`move ${width*.8} ${height*.3}`,'press right']]
].map(([name,acts])=>({view,name,acts}))
const all=['cab','exterior','drone','free','passenger'].flatMap(cases)

const launch='window.__parity=this;this.hud.update(this.rate);return;'
const browser=await openBrowser()
let web
try{
  const context=await browser.newContext({viewport:{width,height},deviceScaleFactor:1,locale:'ko-KR',timezoneId:'Asia/Seoul',serviceWorkers:'block',reducedMotion:'reduce'})
  const page=await context.newPage()
  page.setDefaultTimeout(180000)
  await page.route(/\/assets\/game-[^/]*\.js(\?|$)/,async route=>{
    const response=await route.fetch()
    await route.fulfill({response,body:(await response.text()).replace(/(^|[^\w.$])begin\(\)\s*\{/,m=>m+launch)})
  })
  await page.addInitScript(prefs=>localStorage.setItem('ts:prefs:v1',JSON.stringify(prefs)),
    {muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:true})
  await page.goto(base+'/?'+new URLSearchParams({route:'K3',station:'옥수',dir:'1'}))
  await page.click('#drive')
  await page.waitForFunction(()=>window.__parity)
  const cdp=await context.newCDPSession(page)
  await page.evaluate(()=>{
    const g=window.__parity
    g.stage='on'
    window.__wheels=[]
    addEventListener('wheel',e=>window.__wheels.push([e.deltaX,e.deltaY,e.deltaMode,e.ctrlKey]),{capture:true,passive:true})
  })
  const button=await page.evaluate(()=>{const r=document.querySelector('#game .views button').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2].map(Math.round)})
  const sight=()=>page.evaluate(()=>{
    const w=window.__parity.world,f=w.flight
    return {turn:[w.rot.x,w.rot.y],fov:w.fov,offset:w.offset,gaze:[w.gazeTarget.x,w.gazeTarget.y],flight:[...w.mode==='drone'?[f.yaw,0]:[f.person.yaw,f.person.pitch],f.radius,f.height]}
  })
  const run=async({view,acts})=>{
    await page.mouse.move(1,1)
    await page.evaluate(v=>{const g=window.__parity;g.view(v);g.world.releaseMouse();g.world.reset();g.world.render()},view)
    const [cx,cy]=middle;let at=[cx,cy]
    for(const act of acts){
      const [word,a,b]=act.split(' ')
      if(word==='move'){at=a==='button'?button:[+a,+b];await page.mouse.move(...at)}
      else if(word==='press')await page.mouse.down({button:a})
      else if(word==='release')await page.mouse.up({button:a})
      else if(word==='double')await page.mouse.dblclick(...at)
      else if(word==='wheel'){
        if(b)await page.keyboard.down('Shift')
        await page.mouse.wheel(0,+a)
        if(b)await page.keyboard.up('Shift')
      }else if(word==='pinch')await cdp.send('Input.synthesizePinchGesture',{x:at[0],y:at[1],scaleFactor:+a,gestureSourceType:'mouse'})
      else throw Error(act)
      await page.waitForTimeout(40)
    }
    const end=await sight()
    for(const button of ['left','right','middle'])await page.mouse.up({button})
    return end
  }
  const results=[]
  for(const c of all){
    await page.evaluate(()=>{window.__wheels=[]})
    const end=await run(c)
    results.push({...c,end,wheels:await page.evaluate(()=>window.__wheels)})
  }
  const grids={}
  for(const view of ['cab','free','glide']){
    await page.evaluate(v=>{const g=window.__parity;g.view(v);g.hud.update(1)},view)
    grids[view]=await page.evaluate(step=>{
      const rows=[]
      for(let y=step/2;y<innerHeight;y+=step){let row='';for(let x=step/2;x<innerWidth;x+=step)row+=document.elementFromPoint(x,y)?.id==='view'?'.':'#';rows.push(row)}
      return rows
    },GRID)
  }
  const places=await page.evaluate(()=>[...document.querySelectorAll('#game button')].filter(b=>b.offsetParent).map(b=>{const r=b.getBoundingClientRect();return [b.dataset.act??b.dataset.view??b.id,r.x,r.y,r.width,r.height]}))
  const names=await page.evaluate(step=>{
    const found={}
    for(let y=step/2;y<innerHeight;y+=step)for(let x=step/2;x<innerWidth;x+=step){
      const e=document.elementFromPoint(x,y),b=e?.closest('button,[id]')??e
      if(b&&b.id!=='view')found[`${(x-step/2)/step},${(y-step/2)/step}`]=b.tagName+'#'+b.id+' '+(b.dataset.act??b.dataset.view??'')+' < '+e.tagName+'.'+e.getAttribute('class')
    }
    return found
  },GRID)
  web={button,results,grids,names,places}
}finally{await browser.close()}
await writeFile(join(out,'web.json'),JSON.stringify(web,null,1))
console.log('웹',web.results.length,'사례')
if(o['web-only']){
  for(const r of web.results)console.log(r.view,r.name,JSON.stringify(r.end),JSON.stringify(r.wheels.slice(0,3)),r.wheels.length)
  process.exit()
}

const script=['depart K3 1 옥수 drive']
for(const r of web.results){
  script.push('view '+r.view,'move 1 1','straight')
  for(const act of r.acts)script.push(act.replace('button',web.button.join(' ')))
  script.push('sight','release left','release right','release middle')
}
for(const view of Object.keys(web.grids))script.push('view '+view,'run 0.5','under '+GRID)
const play=join(out,'play.txt')
await writeFile(play,script.join('\n')+'\n')
const prefs=JSON.stringify({muted:true,quality:'low',light:'real',time:'12:00',weather:'clear',shake:false,assist:false,mouseLook:true})
const {stdout}=await promisify(execFile)(binary,['--native','--mute','--size',o.size,'--prefs',prefs,'--play',play],{maxBuffer:1<<26})
await writeFile(join(out,'native.txt'),stdout)
const lines=stdout.split('\n'),sights=lines.filter(l=>l.startsWith('sight ')).map(l=>JSON.parse(l.slice(6)))
const rows=lines.filter(l=>/^under /.test(l)).map(l=>l.slice(6))
assert.equal(sights.length,web.results.length,'네이티브 사례 수')
let wrong=0
const far=(a,b)=>Math.max(...a.map((v,i)=>Math.abs(v-b[i])))
web.results.forEach((r,i)=>{
  const n=sights[i],off=Object.keys(r.end).filter(k=>far([r.end[k]].flat(),[n[k]].flat())>(r.name.includes('동작')?3e-6:1e-9))
  if(!off.length)return
  wrong++
  console.log(`다름 ${r.view} ${r.name}:`,off.map(k=>`${k} 웹 ${JSON.stringify(r.end[k])} 앱 ${JSON.stringify(n[k])}`).join(', '))
})
console.log(`시점 ${web.results.length-wrong}/${web.results.length} 같음`)
let at=0
for(const [view,grid] of Object.entries(web.grids)){
  const mine=rows.slice(at,at+=grid.length)
  const marks=grid.map((r,j)=>[...r].map((c,i)=>c===mine[j]?.[i]?c:c==='#'?'W':'N').join(''))
  const n=marks.join('').match(/[WN]/g)?.length??0
  wrong+=n>0
  console.log(`${view} 포인터 밑 ${n}/${grid.join('').length}칸 다름`)
  if(view==='glide')marks.forEach((r,j)=>[...r].forEach((c,i)=>{if(c==='W')console.log(`  ${i*GRID+GRID/2},${j*GRID+GRID/2} 웹만: ${web.names[i+','+j]}`)
    else if(c==='N')console.log(`  ${i*GRID+GRID/2},${j*GRID+GRID/2} 앱만`)}))
  await writeFile(join(out,view+'.txt'),marks.join('\n')+'\n')
}
process.exit(wrong?1:0)
