import test from 'node:test'
import assert from 'node:assert/strict'
import {device,soundState,words} from '../src/report.ts'

test('all languages have all words',()=>{
  const keys=o=>Object.entries(o).flatMap(([k,v])=>typeof v==='object'?keys(v).map(s=>k+'.'+s):[k])
  for(const w of Object.values(words))assert.deepEqual(keys(w),keys(words.ko))
})

test('the kind of device, without the whole user agent',()=>{
  const safari='AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Mobile/15E148 Safari/604.1'
  const chrome='AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0'
  for(const [agent,fingers,wanted] of [
    ['Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) '+safari,5,['iPhone','iOS 18.7','Safari 26.1']],
    ['Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.1 Safari/605.1.15',5,['iPad','iPadOS','Safari 26.1']],
    [`Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) ${chrome} Safari/537.36`,0,['Mac','macOS','Chrome 143']],
    [`Mozilla/5.0 (Windows NT 10.0; Win64; x64) ${chrome} Safari/537.36 Edg/143.0.0.0`,10,['PC','Windows','Edge 143']],
    [`Mozilla/5.0 (Linux; Android 10; K) ${chrome} Mobile Safari/537.36`,5,['Android phone','Android','Chrome 143']],
    [`Mozilla/5.0 (Linux; Android 15; SM-S921N) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/29.0 Chrome/136.0.0.0 Mobile Safari/537.36`,5,['Android phone','Android 15','Samsung Internet 29']],
    ['Mozilla/5.0 (X11; Linux x86_64; rv:145.0) Gecko/20100101 Firefox/145.0',0,['PC','Linux','Firefox 145']],
    ['something else',0,[undefined,undefined,undefined]],
  ])assert.deepEqual(Object.values(device(agent,fingers)),wanted)
})

test('the state of the sound',()=>{
  assert.equal(soundState(words.ko,{muted:false,volume:.8},{state:'running'},[{lang:'ko-KR'},{lang:'en-US'}]),'음량 80% · running · 음성 2(한국어 1)')
  assert.equal(soundState(words.en,{muted:true,volume:.8}),'Off')
})
