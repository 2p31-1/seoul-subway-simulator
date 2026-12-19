// Run the native off-screen renderer at a pose. No window is opened.
import {execFile} from 'node:child_process'
import {rm,writeFile} from 'node:fs/promises'
import {promisify} from 'node:util'
import {fileURLToPath} from 'node:url'

const run=promisify(execFile)
export const binary=process.env.METAL_BIN||fileURLToPath(new URL('../../native/metal/target/release/seoul-metal',import.meta.url))

/** With 'native' the ported scene is drawn and no web code runs. The others
 * take the scene from the web: with 'app' the executable runs its code and
 * draws the canvases itself, else Chrome or Node packs the scene before. */
export async function captureScene(pose,file,engine){
  if(engine==='app'||engine==='native'){
    const input=file+'.json'
    try{
      await writeFile(input,JSON.stringify(pose))
      const {stdout,stderr}=await run(binary,['--scene',input,...(engine==='native'?['--native']:[]),'--capture',file,'--size',pose.size.join('x'),'--headless','--mute'],{timeout:300000,maxBuffer:1e7})
      return {unsupported:[...stdout.split('\n').filter(l=>l.startsWith('빠진 그리기')),...stderr.split('\n').filter(l=>l.startsWith('장면 ')),...(pose.hud||pose.screen?['hud']:[])]}
    }finally{await rm(input,{force:true})}
  }
  const scene=file+'.scn',dump=fileURLToPath(new URL('../../native/metal/scripts/scene-dump.mjs',import.meta.url))
  try{
    const made=await run('node',[dump,pose.id,'--engine',engine,'-o',scene],{timeout:300000,maxBuffer:1e8})
    const tally=JSON.parse(made.stdout.trim().split('\n').at(-1))
    const {stdout}=await run(binary,['--scene',scene,'--capture',file,'--size',pose.size.join('x'),'--headless','--mute'],{timeout:180000,maxBuffer:1e7})
    return {tally,unsupported:[...tally.errors,...stdout.split('\n').filter(l=>l.startsWith('빠진 그리기')),...(pose.hud||pose.screen?['hud']:[])]}
  }finally{await rm(scene,{force:true})}
}
