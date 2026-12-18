// Does a drive sent as changes end at the same picture as the whole scene?
// The scene host runs a scripted drive in Node and writes one full bundle,
// a bundle of changes per step, and a fresh full bundle of the last moment.
// node scripts/parity/sequence.mjs <결과 폴더> [--metal <실행 파일>] [이름 ...]
// Canvas pixels are empty in Node, so signs and facades are black in both.
import fs from 'node:fs'
import {join,resolve} from 'node:path'
import {spawnSync} from 'node:child_process'
import {loadPoses,selectPoses} from './poses.mjs'
import {openBrowser} from './web.mjs'
import {compare,openComparer} from './compare.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'

// [seconds of driving, new settings]. A bundle follows each row.
const plain=n=>Array.from({length:n},()=>[1.5,{}])
const drives={
  // Two or more 250 m street cells, the 60 m track cells, and every weather.
  weather:{pose:'front-yeoncheon',speed:80,steps:[...plain(6),[1,{weather:'rain'}],...plain(4),[1,{weather:'snow'}],...plain(4),[1,{weather:'cloudy'}],...plain(2),[1,{weather:'clear'}],...plain(2)]},
  'weather-snow':{pose:'front-yeoncheon',speed:80,steps:[...plain(3),[1,{weather:'rain'}],...plain(3),[1,{weather:'snow'}],...plain(3)]},
  // The reflection follows the train over the river.
  river:{pose:'front-dongho-rain',speed:70,steps:plain(12)},
  // A long run that replaces the 4 km ground tile under the train.
  tiles:{pose:'drone-unsil',speed:100,steps:Array.from({length:30},()=>[6,{}])},
  tunnel:{pose:'front-cheongdam-rain',speed:75,steps:plain(40)}
}
const args=process.argv.slice(2),at=args.indexOf('--metal')
const metal=resolve(at<0?'native/metal/target/release/seoul-metal':args.splice(at,2)[1])
const [folder,...names]=args
if(!folder){console.error('결과 폴더를 지정하세요.');process.exit(1)}
const out=resolve(folder)
fs.mkdirSync(out,{recursive:true})
const code=join(out,'host.js')
await bundle(code)
const source=fs.readFileSync(code,'utf8'),poses=await loadPoses()
const rest=ms=>new Promise(ok=>setTimeout(ok,ms))
const browser=await openBrowser(),page=await openComparer(browser)
let failed=0
try{
  for(const name of names.length?names:Object.keys(drives)){
    const {pose,speed,steps}=drives[name],box=load(source),{host}=box,dir=join(out,name)
    fs.rmSync(dir,{recursive:true,force:true});fs.mkdirSync(dir)
    const files=[]
    const save=(tag,buffer)=>{const f=join(dir,tag+'.scn');fs.writeFileSync(f,Buffer.from(buffer));files.push(f);return f}
    const settle=async()=>{
      for(let quiet=0,i=0;quiet<3&&i<200;i++){await rest(25);host.render();quiet=host.pending()||box.hostLoading?.()?0:quiet+1}
    }
    await host.open(selectPoses(poses,[pose])[0])
    if(host.error)throw Error(host.error)
    await settle()
    const {world,sim}=host,start=sim.position
    save('000',host.take())
    let now=1e6
    for(const [k,[seconds,settings]] of steps.entries()){
      Object.assign(host.prefs,settings)
      // Hold the speed. Signals and stops are not under test.
      for(let t=0;t<seconds;t+=.05){sim.elapsed+=.05;sim.speed=speed/3.6;sim.position=Math.min(sim.course.length-300,sim.position+sim.speed*.05)}
      now+=seconds*1000
      world.render(now)
      await settle()
      if(k===steps.length-1){world.rivers.mirroredAt=-1;world.render(now)}
      save(String(k+1).padStart(3,'0'),host.take())
    }
    // Repeat the last frame through an empty packer.
    const {renderer}=world,Packer=renderer.packer.constructor,old=renderer.packer
    renderer.packer=Object.assign(new Packer(renderer),{probeOf:old.probeOf,probeSerial:old.probeSerial,images:old.images,imageSerial:old.imageSerial,programs:old.programs,keys:old.keys})
    world.rivers.mirroredAt=-1;world.render(now)
    const whole=save('whole',host.take())
    host.close()
    const run=spawnSync(metal,[...files.flatMap(f=>['--scene',f]).concat('--capture',join(dir,'whole.png')).flatMap(a=>a),'--size','1440x810'],{encoding:'utf8'})
    if(run.status)throw Error(run.stderr||run.stdout)
    const last=files.at(-2),chain=files.slice(0,-1).flatMap(f=>f===last?['--scene',f,'--capture',join(dir,'changes.png')]:['--scene',f])
    const again=spawnSync(metal,[...chain,'--size','1440x810'],{encoding:'utf8'})
    if(again.status)throw Error(again.stderr||again.stdout)
    fs.writeFileSync(join(dir,'log.txt'),again.stdout)
    const {metrics,...m}=await compare(page,{web:join(dir,'whole.png'),metal:join(dir,'changes.png'),title:name+' 전체 | 변경분',notes:[]},dir)
    const mb=list=>(list.reduce((n,f)=>n+fs.statSync(f).size,0)/1e6).toFixed(1)
    const skipped=again.stdout.match(/빠진 그리기.*/g)??[]
    const ok=m.ssim>.999&&!skipped.length
    failed+=!ok
    console.log(ok?'일치':'차이',name,`${(sim.position-start).toFixed(0)} m, 묶음 ${files.length-1}개, 변경분 ${mb(files.slice(1,-1))} MB, 전체 ${mb([whole])} MB, SSIM ${m.ssim.toFixed(5)}, ΔE ${m.deltaE.toFixed(3)}`,...new Set(skipped))
    for(const f of files)fs.rmSync(f)
  }
}finally{await browser.close()}
process.exitCode=failed?1:0
