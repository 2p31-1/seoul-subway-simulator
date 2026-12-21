// 운전실 화면만 헤드리스 브라우저에서 그려 PNG로 저장한다. 실물 사진과 견줄 때 쓴다.
//   node scripts/seoul/cab-screens.mjs <폴더> [K2 K9 ...]
import {mkdir,readFile,writeFile} from 'node:fs/promises'
import {build} from 'vite'
import {chromium} from 'playwright'

const [out,...only]=process.argv.slice(2)
if(!out)throw new Error('저장할 폴더를 주세요')
await mkdir(out,{recursive:true})
const entry=`
import {getTrainSpec} from '/src/train/fleet.ts'
import {trainMonitor,monitorOf} from '/src/train/tgis.ts'
import {dialOf,trainSpeed} from '/src/train/cab-speed.ts'
import {airportDisplay} from '/src/train/airport-display.ts'
import {BrakeBlend} from '/src/seoul/brake-blend.ts'
const trains=[['K1','312025'],['K1','311047'],['K2'],['K3'],['K4'],['K5'],['K6'],['K7'],['K8'],['K9'],['Ka'],['Kb'],['Kc'],['Kd'],['Ke'],['KeX'],['Kf'],['Kg'],['Kh'],['Ki'],['Kl'],['Km'],['Ko'],['Kp']]
const cases={
  run:{speed:47.3,limit:65,notch:3,left:0,right:0,stopped:false,remaining:612},
  brake:{speed:32,limit:45,notch:-5,left:0,right:0,stopped:false,remaining:96},
  stop:{speed:0,limit:45,notch:-7,left:0,right:1,stopped:true,remaining:0},
  emergency:{speed:21,limit:45,notch:-9,left:0,right:0,stopped:false,remaining:240},
}
window.shots=()=>{
  const list=[]
  for(const [code,number] of trains)for(const [name,v] of Object.entries(cases)){
    const train=getTrainSpec(code,number),brakes=new BrakeBlend(train)
    if(v.notch<0)for(let i=0;i<4;i++)brakes.update(.4,-v.notch/8,v.speed,v.notch===-9,true)
    const s={train,next:'동대문역사문화공원',destination:'대화',number:'S2054',now:32591,ato:false,brakes,...v}
    if(code!=='K2'&&code!=='K5'){s.next='옥수';s.destination='오금'}
    if(code==='K4'||code==='K1')s.changeover={power:'DC',signal:code==='K4'?'ATC':'ATS',neutral:false,tractionBlocked:false,notice:name==='brake'?'교직전환 예고 · AC 전환':'',distance:240}
    const add=(kind,w,draw)=>{
      const c=document.createElement('canvas');c.width=w;c.height=340
      draw(c.getContext('2d'));list.push([(number??code)+'.'+kind+'.'+name,c.toDataURL('image/png')])
    }
    if(code==='Ke')add('airport',1024,p=>airportDisplay(p,s))
    else add('monitor',512,p=>trainMonitor(p,s))
    const dial=dialOf(code)
    if(dial)add('speed',512,p=>trainSpeed(p,dial,{...s,squash:/^K[2-8]/.test(code)?.77:1.03}))
  }
  return list
}`
const id='\0cab-screens'
const bundle=await build({configFile:false,logLevel:'error',root:process.cwd(),publicDir:false,
  plugins:[{name:'entry',resolveId:s=>s==='cab-screens'?id:undefined,load:s=>s===id?entry:undefined}],
  build:{write:false,minify:false,rollupOptions:{input:'cab-screens',output:{format:'iife'}}}})
const code=[bundle].flat()[0].output[0].code
const browser=await chromium.launch({channel:'chrome',headless:true,args:['--mute-audio']})
try{
  const page=await browser.newPage()
  // 게임과 같은 글꼴 규칙. 글꼴 파일은 싣지 않으므로 설치된 것만 쓴다.
  const faces=(await readFile('src/seoul/style.css','utf8')).match(/@font-face\{[^}]*\}/g).join('')
  await page.setContent(`<style>${faces}</style><p style="font:600 20px Korail">운전 <b>정보</b></p>`)
  await page.evaluate(()=>document.fonts.ready)
  await page.addScriptTag({content:code})
  for(const [name,url] of await page.evaluate(()=>window.shots())){
    if(only.length&&!only.includes(name.split('.')[0]))continue
    await writeFile(out+'/'+name+'.png',Buffer.from(url.split(',')[1],'base64'))
  }
}finally{await browser.close()}
