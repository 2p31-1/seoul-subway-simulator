// 달리던 앱을 kill -9로 끝내고 다시 열어 이어지는지 본다. 창과 소리는 없다.
//   node scripts/kill-ride.mjs target/release/seoul-metal [그림 폴더]
import assert from 'node:assert/strict'
import {spawn} from 'node:child_process'
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'

const [app,shots]=process.argv.slice(2),root=mkdtempSync(join(tmpdir(),'kill-ride-'))
const place=name=>{const folder=join(root,name);mkdirSync(folder);return {folder,file:join(folder,'ride.json')}}
/** 끝까지 돌리거나, 출력에 stop이 나오면 죽인다. */
function run({folder,file},script,{stop,real=false}={}){
  const text=join(folder,'script.txt')
  writeFileSync(text,script)
  const child=spawn(app,['--native','--mute','--play',text,'--ride',file,'--size','960x600','--prefs',JSON.stringify({muted:true,quality:'low',time:'12:00'}),...real?['--pace','--hasty']:[]])
  let out=''
  child.stderr.on('data',d=>out+=d)
  child.stdout.on('data',d=>{
    out+=d
    if(stop?.test(out))child.kill('SIGKILL')
  })
  return new Promise(done=>child.on('close',(code,signal)=>done({code,signal,out})))
}
const names=['stage','phase','view','station','notch','speed','position','elapsed','doors','stops']
const print='print '+names.join(' ')
const values=out=>Object.fromEntries(names.map(n=>[n,out.match(new RegExp('^'+n+' = (.*)$','m'))?.[1]]))
// [이름, 떠난 뒤에 하는 일, 이어졌을 때의 시점, 죽기까지 더 달리는 초]
// 시점은 바꿀 때가 아니라 5초마다 남으므로 비행은 한 번 남을 때까지 기다린다.
const moments=[
  ['drive','until speed > 40','Passenger',7.3],['doors','run 0.5','Passenger',1.5],['pause','until speed > 20\nkey Escape','Passenger',1.5],['fly','until speed > 20\nkey Digit0\nrun 1','Glide',6.5]
]
async function die([name,script,view,wait]){
  const at=place(name),{folder,file}=at
  // 진짜 시간으로 달리다가 죽는다. 바쁜 컴퓨터에서는 게임이 느려지므로 게임의 시각으로 잰다.
  const first=await run(at,`depart K3 1 옥수 ride\n${script}\nrun ${wait}\n${print}\nrun 60\n`,{stop:/^stops = /m,real:true})
  assert.equal(first.signal,'SIGKILL',name+'\n'+first.out)
  const saved=JSON.parse(readFileSync(file,'utf8')),before=values(first.out)
  const lost=Number(before.elapsed)-saved.sim.elapsed
  assert.ok(lost<5.2,name+': '+lost+'초를 잃음')
  assert.deepEqual(readdirSync(folder).filter(f=>f!=='script.txt'&&f!=='ride.new'),['ride.json'])
  const shot=what=>shots?`shot ${join(shots,`app-kill-${name}-${what}.png`)}\n`:''
  const again=await run(at,`run 0.2\n${shot('start')}push 계속하기\nopen\n${print}\nrun 1\n${shot('resumed')}expect stage = Pause\nexpect elapsed = ${saved.sim.elapsed.toFixed(3)}\nkey Escape\nrun 3\nexpect stage = On\nexpect elapsed > ${saved.sim.elapsed+2.9}\n${shot('after')}`)
  assert.equal(again.code,0,name+'\n'+again.out)
  const now=values(again.out)
  assert.equal(now.stage,'Pause')
  assert.equal(now.view,view)
  for(const [k,v] of [['position',saved.sim.position],['speed',saved.sim.speed*3.6],['doors',saved.sim.doors]])assert.equal(now[k],v.toFixed(3),name+' '+k)
  assert.equal(now.notch,String(saved.sim.notch))
  console.log(`${name}: ${now.phase} ${now.speed} km/h, 저장 ${(readFileSync(file).length/1024).toFixed(1)} KB, 마지막 저장은 끝나기 ${lost.toFixed(1)}초 전, 시점 ${saved.look.view}`)
}
try{
  // 둘씩 나누어 함께 돌린다.
  await Promise.all([moments.slice(0,2),moments.slice(2)].map(async some=>{for(const m of some)await die(m)}))
  const at=place('left'),{file}=at
  // 스스로 나가면 남지 않는다.
  const left=await run(at,'depart K3 1 옥수 ride\nrun 1\nkey Escape\npush 노선도로 돌아가기\nrun 0.2\n')
  assert.equal(left.code,0,left.out)
  assert.throws(()=>readFileSync(file))
  writeFileSync(file,'{"version":1,"key":')
  const broken=await run(at,'run 0.2\n')
  assert.equal(broken.code,0,broken.out)
  assert.throws(()=>readFileSync(file))
  console.log('나가기와 깨진 파일: 지워짐')
}finally{rmSync(root,{recursive:true,force:true})}
