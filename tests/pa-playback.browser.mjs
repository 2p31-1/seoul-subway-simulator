// Requires npm run dev and installed Korean and English speech voices.
// This exercises the real browser speech service at low volume.
import assert from 'node:assert/strict'
import {existsSync} from 'node:fs'
import {chromium} from 'playwright'

const browser=await chromium.launch({
  ...(process.env.CHROME?{executablePath:process.env.CHROME}:existsSync(chromium.executablePath())?{}:{channel:'chrome'}),
  args:['--disable-gpu','--mute-audio']
})
try{
  const errors=[]
  const page=await browser.newPage({locale:'ko-KR'})
  page.on('pageerror',e=>errors.push(e.message))
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
  // Keep the document in Korean and isolate audio from WebGL. A user
  // gesture activates the real audio context and speech synthesizer.
  await page.route('**/pa-test',route=>route.fulfill({
    contentType:'text/html',
    body:'<!doctype html><html lang="ko"><body><div id="heads-up"></div><button>Start</button></body></html>'
  }))
  await page.routeWebSocket(/.*/,()=>{})
  await page.goto('http://127.0.0.1:5287/pa-test')
  await page.evaluate(async()=>{
    const [{RailAudio},{departure},{Simulation},{Course},db]=await Promise.all([
      import('/src/audio.ts'),import('/src/seoul/network.ts'),import('/src/simulation.ts'),
      import('/src/course.ts'),fetch('/data/seoul.json').then(r=>r.json())
    ])
    const {plan,tracks}=departure(db,'K1',db.K1.stops.findIndex(s=>s[1]==='용산'),1)
    const sim=new Simulation(new Course(plan.line,1,tracks),plan,'ride')
    const ctx=new AudioContext()
    const audio=new RailAudio(ctx,plan.line)
    document.querySelector('button').onclick=async()=>{
      await ctx.resume()
      await audio.init()
      audio.update(sim,'passenger',false,.06,1)
      window.emit=event=>{
        window.spoken=[]
        audio.event(event,sim)
      }
    }
    const speak=speechSynthesis.speak.bind(speechSynthesis)
    speechSynthesis.speak=line=>{
      const entry={text:line.text,lang:line.lang,voice:line.voice?.name,locale:line.voice?.lang}
      window.spoken.push(entry)
      line.addEventListener('start',()=>entry.start=performance.now())
      line.addEventListener('end',()=>entry.end=performance.now())
      line.addEventListener('error',e=>entry.error=e.error)
      speak(line)
    }
  })
  await page.click('button')
  await page.waitForFunction(()=>window.emit&&['ko','en'].every(lang=>
    speechSynthesis.getVoices().some(v=>v.lang.slice(0,2).toLowerCase()===lang)))
  for(const [name,english] of [['depart',/bound for Incheon/],['approach',/Noryangjin.*Line number 9/]]){
    await page.evaluate(event=>window.emit(event),name)
    await page.waitForFunction(()=>window.spoken.some(s=>s.error)||window.spoken[1]?.end,null,{timeout:45000})
    const lines=await page.evaluate(()=>window.spoken)
    console.log(name,lines)
    assert.equal(lines.length,2)
    for(const [i,prefix] of ['ko','en'].entries()){
      const line=lines[i]
      assert.ok(line.start<line.end)
      assert.ok(line.voice)
      assert.equal(line.locale.replaceAll('_','-'),line.lang)
      assert.equal(line.lang.slice(0,2).toLowerCase(),prefix)
    }
    assert.ok(lines[0].end<=lines[1].start)
    assert.match(lines[1].text,english)
    assert.doesNotMatch(lines[1].text,/\p{Script=Hangul}/u)
  }
  assert.deepEqual(errors,[])
}finally{
  await browser.close()
}
