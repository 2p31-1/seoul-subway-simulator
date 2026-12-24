import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {device,reportAddress,soundState,words} from '../src/report.ts'

const read=address=>{
  const url=new URL(address)
  return {page:url.origin+url.pathname,title:url.searchParams.get('title'),body:url.searchParams.get('body')}
}

test('the app writes the same address',()=>{
  // native/metal/src/ui/native/report.rs has the same facts.
  const facts={line:'3호선 & #1',bound:'오금행',station:'옥수 → 압구정',view:words.ko.views.free,sound:"100% '가' (나)\n+?=/😀"}
  const address=reportAddress(words.ko,facts)
  assert.equal(address,readFileSync(new URL('../native/metal/src/ui/native/report-address.txt',import.meta.url),'utf8').trimEnd())
  const {page,title,body}=read(address)
  assert.equal(page,'https://github.com/2p31-1/seoul-subway-simulator/issues/new')
  assert.equal(title,'문제 신고: 3호선 & #1 오금행')
  assert.ok(body.endsWith("### 앱과 기기\n- 노선: 3호선 & #1\n- 방향: 오금행\n- 역: 옥수 → 압구정\n- 시점: 걷기\n- 소리: 100% '가' (나)\n+?=/😀\n"),body)
  // GitHub refuses addresses above about 8,000 characters.
  assert.ok(reportAddress(words.ko,{...facts,sound:'가'.repeat(5000)}).length<6000)
})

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
