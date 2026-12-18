// Capture a pose with the complete native application: the web page and
// scene in JavaScriptCore, the Metal scene renderer and the native
// interface. `--live --play` runs off screen and silently.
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
  script.push('shot '+file)
  const list=file+'.play'
  await writeFile(list,script.join('\n')+'\n')
  const prefs={muted:true,quality:'high',light:'real',time:pose.time,weather:pose.weather,shake:false,assist:false,
    terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false}
  const args=['--live','--mute','--size',pose.size.join('x'),'--wall',String(Date.parse(pose.date+'T12:00:00+09:00')),
    '--prefs',JSON.stringify(prefs),'--play',list]
  const {stdout,stderr}=await run(binary,args,{timeout:600000,maxBuffer:1e7})
  await rm(list)
  return {unsupported:[],args,log:(stdout+stderr).trim().split('\n').slice(-6)}
}
