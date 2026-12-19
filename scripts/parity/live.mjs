// Capture a pose with the complete application, off screen and silently:
// captureLive with the web page and its scene in JavaScriptCore (feature
// web-oracle), captureNative with the ported game of the ordinary window.
import {execFile} from 'node:child_process'
import {readFile,rm,writeFile} from 'node:fs/promises'
import {promisify} from 'node:util'
import {binary} from './metal.mjs'

const run=promisify(execFile)
// Taken from the source: an edit of web.mjs would discard every cached
// web image.
const arrange=/\nfunction arrange\(p\)\{[^]*?\n\}\n/.exec(await readFile(new URL('web.mjs',import.meta.url),'utf8'))[0].trim()
const outside={select:'',search:'#find',settings:'#options',help:'#guide',schedule:'#schedule'}

// Runs inside the page: the same choices as captureWeb makes by hand.
function choose(p){
  const $=s=>document.querySelector(s)
  const regional=$('#regional')
  if(/^K[1-9]/.test(p.route))$(`[data-key=${p.route.slice(0,2)}]`).click()
  else{regional.value=p.route.slice(0,2);regional.onchange()}
  if($('#route').value!==p.route){$('#route').value=p.route;$('#route').onchange()}
  $('#station').value=String(p.from.index);$('#station').onchange()
  const button=$(`#direction [data-dir="${p.dir}"]`)
  if(button.getAttribute('aria-pressed')!=='true')button.click()
}

/** A script file holds one command per line, so every source is put on a
 * single line by way of JSON. */
const js=(f,...args)=>`js (0,eval)(${JSON.stringify(`(${f})(${args.map(a=>JSON.stringify(a)).join(',')})`)})`

export async function captureLive(pose,file){
  if(pose.service||pose.then)throw Error('웹 코드로 도는 앱은 service와 then을 받지 않습니다')
  const script=[js(choose,pose)]
  if(pose.screen in outside){
    if(outside[pose.screen])script.push(`js document.querySelector('${outside[pose.screen]}').click()`,'js document.activeElement.blur()')
    script.push('run .4')
  }else{
    script.push(
      `js document.querySelector('#drive').click()`,
      `until game.current?.stage==='on'||!document.querySelector('#toast').hidden`,
      `js globalThis.__parity=game.current;game.current.stage='pause'`,
      js(arrange,pose))
    // Stations and tiles are built over several frames.
    for(let i=0;i<12;i++)script.push('js __parity.world.render(),__parity.hud.update(1)','run .1')
    if(pose.screen)script.push(js(s=>{
      const g=globalThis.__parity
      g.stage='on'
      g.action({pause:'pause',stops:'line',chart:'chart'}[s])
    },pose.screen),'run .1')
    script.push(`js document.querySelector('#toast').hidden=true`,
      `js document.querySelector('#hud-return').setAttribute('style','visibility:hidden')`,
      `js __parity.world.render()`)
  }
  return play('--live',pose,file,script)
}

// Middle of the buttons of the start screen at 1440x810.
const buttons={select:'',search:'549 116',settings:'1355 36',help:'1398 36',schedule:'208 680'}

export async function captureNative(pose,file){
  const script=[],look=file+'.pose.json',trip=station=>[pose.route,pose.dir,station].join(' ')
  if(pose.screen in buttons){
    if(String(pose.size)!=='1440,810')throw Error('buttons are known for 1440x810 only')
    script.push('pick '+trip(pose.from.name),'run .1')
    if(buttons[pose.screen])script.push('click '+buttons[pose.screen])
    script.push('run .4')
  }else{
    // The same data for the trip and for the place on the way.
    await writeFile(look,JSON.stringify({...pose,station:pose.code}))
    script.push('begin '+look)
    if(pose.then)script.push('set '+JSON.stringify({...preferences(pose),...pose.then}))
    if(pose.screen)script.push('key '+{pause:'KeyP',stops:'KeyL',chart:'KeyG'}[pose.screen],'run .5')
  }
  try{return await play('--native',pose,file,script)}finally{await rm(look,{force:true})}
}

const preferences=pose=>({muted:true,quality:'high',light:'real',time:pose.time,weather:pose.weather,shake:false,assist:false,
  terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false,...pose.prefs})

async function play(engine,pose,file,script){
  const list=file+'.play'
  await writeFile(list,[...script,'shot '+file].join('\n')+'\n')
  const args=[engine,'--mute',...(engine==='--native'&&!pose.hud&&!pose.screen?['--hide-hud']:[]),'--size',pose.size.join('x'),'--wall',String(Date.parse(pose.date+'T12:00:00+09:00')),
    '--prefs',JSON.stringify(preferences(pose)),'--play',list]
  try{
    const {stdout,stderr}=await run(binary,args,{timeout:600000,maxBuffer:1e7})
    return {unsupported:[],args,log:(stdout+stderr).trim().split('\n').slice(-6)}
  }finally{await rm(list,{force:true})}
}
