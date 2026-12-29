// Capture a pose with the complete application, off screen and silently. It
// runs the game of the ordinary window. METAL_BIN names another executable.
import {execFile} from 'node:child_process'
import {rm,writeFile} from 'node:fs/promises'
import {promisify} from 'node:util'
import {fileURLToPath} from 'node:url'

const run=promisify(execFile)
const binary=process.env.METAL_BIN||fileURLToPath(new URL('../../native/metal/target/release/seoul-metal',import.meta.url))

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
    if(pose.then)script.push('set '+JSON.stringify({...preferences(pose),...named(pose.then)}))
    if(pose.screen)script.push('key '+{pause:'KeyP',stops:'KeyL',chart:'KeyG'}[pose.screen],'run .5')
  }
  try{return await play(pose,file,script)}finally{await rm(look,{force:true})}
}

// The app calls some settings by another name than the poses.
const names={soft:'softShadows',mirror:'floorMirror',blur:'motionBlur'}
const named=(prefs={})=>Object.fromEntries(Object.entries(prefs).map(([key,value])=>[names[key]??key,value]))
const preferences=pose=>({muted:true,quality:'high',light:'real',time:pose.time,weather:pose.weather,shake:false,assist:false,
  terrain:true,roads:true,cars:true,passengers:true,fps:false,mouseLook:false,...named(pose.prefs)})

async function play(pose,file,script){
  const list=file+'.play'
  await writeFile(list,[...script,'shot '+file].join('\n')+'\n')
  const args=['--native','--mute',...(!pose.hud&&!pose.screen?['--hide-hud']:[]),...(pose.prefs?.rays?['--soft-rays']:[]),'--size',pose.size.join('x'),'--wall',String(Date.parse(pose.date+'T12:00:00+09:00')),
    '--prefs',JSON.stringify(preferences(pose)),'--play',list]
  try{
    const {stdout,stderr}=await run(binary,args,{timeout:600000,maxBuffer:1e7})
    return {unsupported:[],args,log:(stdout+stderr).trim().split('\n').slice(-6)}
  }finally{await rm(list,{force:true})}
}
