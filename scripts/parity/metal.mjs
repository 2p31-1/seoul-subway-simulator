// Run the native off-screen renderer at a pose. No window is opened.
import {execFile} from 'node:child_process'
import {readFile,rm,writeFile} from 'node:fs/promises'
import {promisify} from 'node:util'
import {fileURLToPath} from 'node:url'

const run=promisify(execFile)
export const binary=process.env.METAL_BIN||fileURLToPath(new URL('../../native/metal/target/release/seoul-metal',import.meta.url))
// Screens which exist in both builds. The remainder has no native counterpart.
const screens={select:['--menu'],help:['--screen','help'],pause:['--screen','pause'],chart:['--map']}

export const absent=pose=>pose.screen&&!screens[pose.screen]?'screen:'+pose.screen:undefined

/** mode 'lens' copies the camera measured in the browser, 'web' evaluates the
 * ported formulas in lens.rs and 'native' keeps the simulator's own views. */
export function metalArguments(pose,mode,camera){
  // The native saloon camera looks towards the rear of the train.
  const turn=mode==='native'&&pose.view==='passenger'?180:0
  const args=['--headless','--mute','--elapsed',pose.elapsed,'--route',pose.route,'--direction',pose.dir,'--station',pose.code,'--offset',pose.offset,
    '--view',pose.view,'--yaw',pose.yaw+turn,'--pitch',pose.pitch,'--time',pose.time,'--speed',pose.speed,'--notch',pose.notch,
    '--weather',pose.weather,'--headlight',pose.headlight?'on':'off','--foglight',pose.foglight?'on':'off','--size',pose.size.join('x')]
  if(pose.doors)args.push('--doors')
  if(!pose.hud)args.push('--hide-hud')
  if(pose.screen)args.push(...screens[pose.screen])
  if(pose.spot)args.push('--spot',pose.spot)
  if(pose.orbit)args.push('--orbit',[pose.orbit.radius??78,pose.orbit.height??54])
  if(mode==='lens'&&camera)args.push('--lens',[...camera.eye,...camera.forward,...camera.up],'--near',camera.near,'--fov',camera.fov)
  else{
    if(pose.world)args.push('--eye',pose.world.slice(0,3),'--look-at',pose.world.slice(3))
    else if(mode!=='native')args.push('--camera','web')
    if(pose.fov)args.push('--fov',pose.fov)
  }
  return [...args,...(pose.metal??[])].map(String)
}

export async function captureMetal(pose,file,mode,camera){
  const state=file+'.json'
  const args=[...metalArguments(pose,mode,camera),'--state',state,'--capture',file]
  const {stdout}=await run(binary,args,{timeout:180000,maxBuffer:1e7})
  const result=JSON.parse(await readFile(state,'utf8'))
  await rm(state)
  return {...result,args:args.slice(0,-4),log:stdout.trim().split('\n').slice(1,3)}
}

/** Run the web scene code, pack its scene and let the Metal build draw that.
 * The camera, the models and the canvases all come from the web. */
export async function captureScene(pose,file,engine){
  if(engine==='app')return captureApp(pose,file)
  const scene=file+'.scn',dump=fileURLToPath(new URL('../../native/metal/scripts/scene-dump.mjs',import.meta.url))
  try{
    const made=await run('node',[dump,pose.id,'--engine',engine,'-o',scene],{timeout:300000,maxBuffer:1e8})
    const tally=JSON.parse(made.stdout.trim().split('\n').at(-1))
    const {stdout}=await run(binary,['--scene',scene,'--capture',file,'--size',pose.size.join('x'),'--headless','--mute'],{timeout:180000,maxBuffer:1e7})
    return {tally,unsupported:[...tally.errors,...stdout.split('\n').filter(l=>l.startsWith('빠진 그리기')),...(pose.hud||pose.screen?['hud']:[])]}
  }finally{await rm(scene,{force:true})}
}

/** The path of the shipped app: the scene code runs in JavaScriptCore and the
 * canvases are drawn with CoreGraphics. Nothing comes from Chrome. */
async function captureApp(pose,file){
  const source=file+'.pose.json'
  try{
    await writeFile(source,JSON.stringify(pose))
    const {stdout,stderr}=await run(binary,['--scene',source,'--capture',file,'--size',pose.size.join('x'),'--headless','--mute'],{timeout:600000,maxBuffer:1e8})
    const lines=stdout.split('\n')
    return {log:lines.slice(1,4),unsupported:[...lines.filter(l=>l.startsWith('빠진 그리기')),
      ...stderr.split('\n').filter(l=>l.trim()&&!l.startsWith('경고: JavaScriptCore JIT')),...(pose.hud||pose.screen?['hud']:[])]}
  }finally{await rm(source,{force:true})}
}

/** Distance between two cameras in metres and degrees. */
export function cameraDelta(a,b){
  if(!a||!b)return
  const angle=(u,v)=>{
    const dot=u.reduce((s,x,i)=>s+x*v[i],0)/Math.hypot(...u)/Math.hypot(...v)
    return Math.acos(Math.min(1,dot))*180/Math.PI
  }
  return {metres:Math.hypot(...a.eye.map((x,i)=>x-b.eye[i])),degrees:angle(a.forward,b.forward),
    roll:angle(a.up,b.up),fov:a.fov-b.fov,near:a.near-b.near}
}
