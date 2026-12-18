// Renders a trip with the real voices of this Mac into a WAV file and checks
// what the page was told about them. Nothing is played.
// node scripts/check-announcement.mjs <output.wav> [executable]
import {execFileSync} from 'node:child_process'
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import assert from 'node:assert/strict'

const [out,app=new URL('../target/release/seoul-metal',import.meta.url).pathname]=process.argv.slice(2)
if(!out)throw Error('node scripts/check-announcement.mjs <output.wav> [executable]')
const dir=mkdtempSync(join(tmpdir(),'announcement-'))
const script=join(dir,'trip.txt')
// 잠원 to 고속터미널, an interchange: closing, departure and approach.
writeFileSync(script,`
until document.querySelector('#drive')
js {globalThis.heard=[];globalThis.t0=performance.now();const at=()=>(performance.now()-t0)/1000;const {speechSynthesis:s}=globalThis,{speak}=s;s.speak=l=>{const e={lang:l.lang,text:l.text,at:at()};heard.push(e);for(const n of ['start','end','error']){const f=l['on'+n];l['on'+n]=x=>{e[n]=at();f?.(x)}}speak(l)}}
js game.depart('K3',1,'338','drive')
until game.state().includes('"stage":"on"')
js globalThis.t0=performance.now()
run 1
key Space
run 6
js {const s=game.current.sim;s.setNotch(5);s.position=s.target.d-1100;s.speed=18;s.setNotch(0)}
run 60
print JSON.stringify(heard)
print performance.now()-t0
`)
try{
  const text=execFileSync(app,['--live','--play',script,'--sound',out,'--size','640x400','--prefs','{"quality":"low"}'],{encoding:'utf8',maxBuffer:1<<24,timeout:540000})
  const value=name=>JSON.parse(text.split('\n').find(l=>l.startsWith(name)).split(' = ').slice(1).join(' = '))
  const heard=value('JSON.stringify(heard)')
  for(const h of heard)console.log(`${h.at.toFixed(2)} s  start +${((h.start??NaN)-h.at).toFixed(2)}  end ${h.end?.toFixed(2)??'cut off'}  ${h.lang}  ${h.text}`)
  const wav=readFileSync(out)
  // The recording also covers the start screen.
  const before=(wav.length-44)/4/48000-value('performance.now()-t0')/1000
  const level=(from,to)=>{
    let sum=0,n=0
    for(let i=44+4*Math.floor((before+from)*48000);i<44+4*Math.floor((before+to)*48000);i+=4,n++)sum+=(wav.readInt16LE(i)/32768)**2
    return 20*Math.log10(Math.sqrt(sum/n))
  }
  const whole=heard.filter(h=>h.end)
  for(const h of whole)console.log(`${h.lang}  ${(h.end-h.start).toFixed(2)} s  ${level(h.start,h.end).toFixed(1)} dBFS`)
  assert(heard.length>=4&&heard.every(h=>h.start!==undefined&&h.error===undefined),'a line failed')
  const i=heard.findLastIndex(h=>h.lang.startsWith('ko'))
  assert(heard[i+1]?.lang.startsWith('en')&&heard[i].end&&heard[i+1].end,'the approach is incomplete')
  assert(Math.abs(heard[i+1].at-heard[i].end-.18)<.05,'pause between the languages')
  assert(level(heard[i].start,heard[i].end)>-30,'the voice is inaudible')
}finally{rmSync(dir,{recursive:true})}
