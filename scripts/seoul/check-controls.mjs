import {chromium} from 'playwright'
import assert from 'node:assert/strict'
import {mkdir} from 'node:fs/promises'

const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
try{
  const page=await browser.newPage({viewport:{width:1440,height:900},locale:'ko-KR'})
  const errors=[]
  page.on('pageerror',e=>errors.push(e.message))
  page.setDefaultTimeout(90000)
  await mkdir('outputs/seoul',{recursive:true})
  const base='http://127.0.0.1:'+Number(process.env.PORT||5287)
  await page.addInitScript(()=>{
    localStorage.setItem('ts:prefs:v1',JSON.stringify({light:'day',quality:'low',muted:false,volume:.45}))
    window.spoken=[]
    const speak=speechSynthesis.speak.bind(speechSynthesis)
    speechSynthesis.speak=u=>{
      window.spoken.push([u.text,u.lang,u.voice?.name])
      speak(u)
    }
  })
  await page.goto(base+'/?route=K1&station=용산')
  const shot=async name=>page.screenshot({path:'outputs/seoul/'+name+'.jpg',quality:91})
  for(const v of ['5111','311047','312014','312025']){
    await page.selectOption('#car-choice',v)
    const image=page.locator('#s-vehicle img')
    await image.evaluate(el=>el.decode())
    assert.ok((await image.getAttribute('src')).endsWith((v==='312025'?'1':v)+'.webp'))
  }
  await page.selectOption('#route','K1S')
  assert.match(await page.locator('#station option:checked').innerText(),/용산/)
  await page.selectOption('#route','K1')
  await shot('start')
  await page.click('#drive')
  await page.waitForSelector('#loading',{state:'hidden'})
  await shot('branches')
  const branch=page.locator('#branch-choice button').filter({hasText:'신창행'})
  await branch.click()
  await page.waitForSelector('#loading',{state:'hidden'})
  await page.locator('#branch-choice button').filter({hasText:'인천행'}).waitFor()
  await page.keyboard.press('Space')
  await page.waitForFunction(()=>!document.querySelector('[data-act=power]').disabled)
  for(const [key,notch] of [['z','P1'],['z','P2'],['q','P1'],['a','N'],['.','B1'],['.','B2'],[',','B1'],['/','EB']]){
    await page.keyboard.press(key)
    const actual=await page.locator('#notch').innerText()
    assert.ok(actual===notch||notch==='EB'&&actual.includes('비상'),key+' got '+actual)
  }
  const spoken=await page.evaluate(()=>window.spoken)
  console.log(spoken)
  assert.ok(spoken.some(([text,lang])=>lang==='ko-KR'&&text.includes('닫습니다')))
  assert.ok(spoken.some(([text])=>text.includes('신창')))
  assert.deepEqual(errors,[])
  console.log('PASS vehicle, junction, door PA, departure PA and BVE controls')
}finally{await browser.close()}
