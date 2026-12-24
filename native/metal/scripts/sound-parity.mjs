// The sound of the app without JavaScript against the web game in the app.
//   node scripts/sound-parity.mjs OUT [file.txt ...] [--app target/release/seoul-metal] [--kept]
// Both play the same keys. What they tell the mixer and the voices has to be
// the same for every display frame. No device is opened.
// The web's part is slow unless the app is signed with jit.entitlements, and
// is kept in OUT: delete <name>-web.txt to record it again. With --kept both
// sides are read from OUT and nothing is played.
import {spawnSync} from 'node:child_process'
import {existsSync,mkdirSync,readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {basename,dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const here=dirname(fileURLToPath(import.meta.url)),argv=process.argv.slice(2)
const at=argv.indexOf('--app'),app=resolve(at<0?join(here,'../target/release/seoul-metal'):argv.splice(at,2)[1])
const old=argv.indexOf('--kept'),kept=old>=0&&!!argv.splice(old,1)
const out=resolve(argv.shift()),folder=join(here,'play/sound')
const files=argv.length?argv:readdirSync(folder).sort().map(f=>join(folder,f))
const db=JSON.parse(readFileSync(join(here,'../../../public/data/seoul.json')))
const common=['--mute','--hz','64','--size','640x400','--wall',String(Date.parse('2026-03-20T12:00:00+09:00')),'--prefs',
  JSON.stringify({muted:false,volume:.74,quality:'low',light:'real',time:'12:00',weather:'clear'})]
mkdirSync(out,{recursive:true})

/** The same script for `--live`. */
const web=text=>text.replace(/^depart (\S+) (\S+) (\S+) ?(\S*).*$/gm,(_,key,dir,name,mode)=>{
  const stop=db[key==='K9X'?'K9':key].stops.find(s=>s.includes(name))
  if(!stop)throw Error(`${key} ${name}`)
  return `js game.depart('${key}',${dir},'${stop[0]}','${mode||'drive'}')\nuntil game.current?.stage==='on'`
})
function play(kind,script,file){
  const run=spawnSync(app,[kind,'--play',script,'--sound',file,...common],{encoding:'utf8',timeout:6e6})
  if(run.status!==0)throw Error(`${kind} ${basename(script)}: ${run.stderr||run.stdout||run.error}`)
  return trips(readFileSync(file,'utf8'))
}
/** For every trip the lines of its display frames, from the first in which it
 * runs until it is left. Scenes open in their own time between the trips. */
function trips(text){
  const same=text
    // The web reports a derailment before the emergency brake applies. The
    // sound of a derailment does not depend on the brakes.
    .replace(/air: \S+ (cut_out.*)cylinder: \S+ (.*derailment: Some)/g,'$1$2')
    .replace(/pump: \S+ (pump_at.*derailment: Some)/g,'$1')
    // `--live` passes the end of the music on in two messages. Either way it
    // fades in 18 ms, as in src/seoul/transfer-music.ts.
    .replaceAll('music-volume 0 0.018\nmusic-stop 0.02\n','music-stop 0.018\n')
  const list=[]
  for(const frame of same.split('tick\n')){
    const lines=frame.split('\n').filter(l=>l&&!l.startsWith('layer '))
    // A derailment ends with two frames at one moment. The web says only in
    // the second that the ride is over, the app in both. Nothing is mixed in
    // between, and the sound of a derailment goes by the last one.
    const crash=lines.flatMap((l,i)=>l.startsWith('frame ')&&l.includes('derailment: Some')?[i]:[])
    for(const i of crash.slice(0,-1).reverse())lines.splice(i,1)
    // So does a ride which ends when the doors are open, if the frame falls on
    // one of the twenty a second. The mixer takes nothing from the first of the
    // two while the train stands, its compressor runs and nobody is in the cab.
    for(let i=lines.length-1;i>0;i--)
      if(lines[i].includes('paused: true')&&/^frame .*speed: 0\.0, .*camera: Passenger, .*pump: true/.test(lines[i])&&
        lines[i-1].replace('paused: false','paused: true')===lines[i])lines.splice(i-1,1)
    const open=lines.indexOf('ride true')
    if(open>=0){
      list.at(-1)?.push(lines.slice(0,open))
      list.push([lines.slice(open)])
    }else list.at(-1)?.push(lines)
  }
  return list.map(all=>{
    const first=all.findIndex(lines=>lines.some(l=>l.startsWith('frame ')&&l.includes('paused: false')))
    if(first<0)throw Error('주행한 프레임이 없음')
    const end=all.findIndex(lines=>lines.includes('ride false'))
    return all.slice(first,end<0?undefined:end+1)
  })
}
// The web runs in JavaScriptCore here. Its sines and hypot are not those of Chrome, which
// the app follows, and the last bit of a curve of the track grows to a few
// millionths of a brake pressure. Give it the functions of Chrome, as in
// scripts/port/chrome-math.mjs. The file comes from
//   cargo build -p seoul-math --release --target wasm32-unknown-unknown --target-dir target
const wasm=process.env.PORT_MATH_WASM??join(here,'../target/wasm32-unknown-unknown/release/seoul_math.wasm')
if(!kept&&!existsSync(wasm))throw Error('seoul_math.wasm이 없음: '+wasm)
const math=kept?'':`js {const f=new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array([${[...readFileSync(wasm)]}]))).exports;`+
  `for(const n of ['sin','cos','tan','asin','acos','atan','exp','expm1','log','log1p','log2','log10','cbrt','asinh','sinh','tanh'])Math[n]=x=>f['js_'+n](+x);`+
  `Math.atan2=(y,x)=>f.js_atan2(+y,+x);`+
  // As V8 adds the squares: scaled by the largest, with what was lost carried on.
  `Math.hypot=(...a)=>{a=a.map(v=>Math.abs(+v));const top=Math.max(0,...a);if(a.length<2||!(top>0&&top<Infinity))return top;`+
  `let sum=0,lost=0;for(const v of a){const n=v/top,add=n*n-lost,next=sum+add;lost=next-sum-add;sum=next}return Math.sqrt(sum)*top}}\n`
/** How far two lines are apart: infinitely, or by their worst number. */
function gap(x,y){
  const number=/-?\d+(?:\.\d+)?(?:e-?\d+)?/g
  if(x===y)return 0
  if(x===undefined||y===undefined||x.replace(number,'#')!==y.replace(number,'#'))return Infinity
  const [p,q]=[x,y].map(v=>v.match(number).map(Number))
  return Math.max(...p.map((v,i)=>Math.abs(v-q[i])))
}
const apart=(x,y)=>Array.from({length:Math.max(x.length,y.length)},(_,i)=>gap(x[i],y[i])).reduce((m,v)=>Math.max(m,v),0)
/** Take the lines for the voice out of the frames and count those which come a
 * frame apart. The recorder renders whole blocks of 128 samples, and a frame
 * of 1/64 s is not a whole number of them. When a line ends right at a frame
 * depends on how long the recording ran before the trip, and with it when the
 * next line begins. Infinite if they differ in anything else. */
function voices(a,b,shift){
  const take=(all,by)=>all.flatMap((lines,i)=>{
    const said=lines.filter(l=>/^(speak|speech|silence)\b/.test(l))
    if(said.length)all[i]=lines.filter(l=>!said.includes(l))
    return said.map(l=>[i-by,l])
  })
  const [p,q]=[[...a],[...b]],[x,y]=[take(p,0),take(q,shift)]
  if(x.length!==y.length||x.some(([i,l],n)=>l!==y[n][1]||Math.abs(i-y[n][0])>1))return Infinity
  a.splice(0,a.length,...p);b.splice(0,b.length,...q)
  return x.filter(([i],n)=>i!==y[n][0]).length
}
// The app announces the doors before they close, calmly, and on some trains
// after a chime, as real crews do. The web does so while they close, in a
// hurry. Only these lines and the chime are left out, by name. All that is
// said besides is compared with its time. When the doors are announced is
// tested in src/port/audio.rs (doors_are_announced_before_they_close).
const doors=new Set(['안전문이 닫힙니다.','출입문 닫습니다.','출입문 닫습니다. 출입문 닫습니다.','출입문이 닫힙니다.',
  '열차가 곧 출발합니다. 출입문 닫습니다.','출입문이 닫힙니다. 물러서 주시기 바랍니다.',
  '열차 곧 출발합니다. 출입문 닫습니다. 출입문 닫습니다.','열차 출입문 닫습니다. 출입문 닫습니다.',
  '출입문이 닫힙니다. 문에서 물러나 주시기 바랍니다. 출입문이 닫힙니다.',
  'Train is ready to depart. The doors are closing.','The doors are closing. Please stand clear.','The doors are closing.'])
/** Take the announcements of the doors out of a trip, with their samples and
 * their end if they were cut off. Returns what was said and the chimes. */
function withoutDoors(all){
  const said=[]
  let chimes=0,closing=false
  for(const [i,lines] of all.entries())all[i]=lines.filter(l=>{
    if(l.startsWith('chime ')){chimes++;return false}
    const text=/^speak \S+ \S+ \S+ (.*)$/.exec(l)?.[1]
    if(text!==undefined){
      closing=doors.has(text)
      if(closing)said.push(text)
      return !closing
    }
    return !(closing&&/^(speech|silence)\b/.test(l))
  })
  return {said,chimes}
}
let failed=false
for(const file of files){
  const name=basename(file,'.txt'),text=readFileSync(file,'utf8')
  const live=join(out,name+'-live.play'),own=join(out,name+'-native.play')
  if(!kept)writeFileSync(live,math+web(text))
  // The first frame of the trip does not count for `--native`, which goes on
  // as soon as the scene is there. Its `down` and `up` take no frame either.
  if(!kept)writeFileSync(own,text.replace(/^(depart|down|up) .*$/gm,'$&\nrun 0.01'))
  const reference=join(out,name+'-web.txt'),result=join(out,name+'-native.txt')
  const there=existsSync(reference)?trips(readFileSync(reference,'utf8')):play('--live',live,reference)
  const ours=kept?trips(readFileSync(result,'utf8')):play('--native',own,result)
  if(there.length!==ours.length)throw Error(`${name}: 운행 ${there.length}개와 ${ours.length}개`)
  for(const [n,a] of there.entries()){
    const b=ours[n],[asked,early]=[a,b].map(withoutDoors)
    // The same announcements in the same order. The web has no chime.
    const same=JSON.stringify(asked.said)===JSON.stringify(early.said)&&asked.chimes===0
    if(!same){
      failed=true
      console.log('  문 닫힘 방송이 다름: 웹',asked.said,asked.chimes,'앱',early.said)
    }
    // The replays take a frame more or less to notice that the scene is there.
    // Both count in steps of 1/64 s. The clocks begin elsewhere, and with 1/60
    // the sums would end a buzzer one step of the simulation earlier or later.
    const compare=shift=>{
      // The very first values come twice from the app, a frame early.
      const from=Math.max(1,-shift),to=Math.min(a.length,b.length-shift)-1
      const off=Array.from({length:to-from},(_,i)=>apart(a[from+i],b[from+i+shift]))
      return {shift,from,wrong:off.flatMap((v,i)=>v>1e-6?[from+i]:[]),worst:off.filter(v=>v<=1e-6).reduce((m,v)=>Math.max(m,v),0)}
    }
    const count=a.flat().reduce((n,l)=>{const k=l.split(' ')[0];n[k]=(n[k]??0)+1;return n},{})
    const strict=[0,1,-1,2,-2,3,-3].map(compare).reduce((m,v)=>v.wrong.length<m.wrong.length?v:m)
    const late=strict.wrong.length?voices(a,b,strict.shift):0
    const {shift,wrong,worst}=late&&late<Infinity?compare(strict.shift):strict
    console.log(`${name}${there.length>1?` ${n+1}번째 운행`:''}: 웹 ${a.length}, 앱 ${b.length}프레임, 시작 차이 ${shift}, 다른 프레임 ${wrong.length}, ${late&&late<Infinity?`한 프레임 어긋난 음성 명령 ${late}, `:''}나머지의 최대 차이 ${worst.toExponential(1)}, 뺀 문 닫힘 방송 ${early.said.length}줄과 알림음 ${early.chimes}`,JSON.stringify(count))
    for(const i of wrong.slice(0,6)){
      console.log(`  ${(i/64).toFixed(2)}초`)
      a[i].forEach(l=>console.log('    웹',l));b[i+shift].forEach(l=>console.log('    앱',l))
    }
    if(wrong.length||Math.abs(a.length-b.length)>6)failed=true
  }
}
if(failed)process.exitCode=1
