// 웹 시작 화면에서 출발해 Game이 진행하는 장면의 묶음을 받는다.
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {bundle} from './build.mjs'
import {load} from './node.mjs'

test('운행과 장면이 한 문맥에서 돈다',async()=>{
  const file=path.join(fs.mkdtempSync(path.join(os.tmpdir(),'scene-app-')),'app.js')
  await bundle(file,{app:true})
  const stored=JSON.stringify({'ts:prefs:v1':JSON.stringify({quality:'high',time:'12:00'})})
  const box=load(`native.load=()=>${JSON.stringify(stored)};native.save=()=>{};native.query='';\n`+fs.readFileSync(file,'utf8'))
  const wall=Date.parse('2026-03-20T12:00:00+09:00');let now=0
  const step=async n=>{for(let i=0;i<n;i++){box.evaluate(`game.tick(${now+=16},${wall+now})`);await new Promise(r=>setTimeout(r))}}
  await step(20)
  box.evaluate("game.resize(1440,810,1);game.layout('#view',0,0,1440,810)")
  assert.equal(box.evaluate("game.depart('K3',1,'326','drive')"),true)
  for(let i=0;i<400&&box.evaluate('game.current?.stage')!=='on';i++)await step(5)
  assert.equal(box.evaluate('game.current?.stage'),'on')
  const take=()=>{const b=Buffer.from(box.evaluate('host.take()'));return JSON.parse(b.toString('utf8',16,16+b.readUInt32LE(4)))}
  const first=take()
  assert.ok(first.full&&first.draw.length>300&&first.pass.at(-1).name==='main')
  await step(30)
  const next=take()
  assert.ok(!next.full&&next.draw.length<first.draw.length/4&&next.pass.at(-1).name==='main')
  assert.deepEqual([...box.evaluate('game.errors')],[])
})
