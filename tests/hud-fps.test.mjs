import test from 'node:test'
import assert from 'node:assert/strict'
import {Hud} from '../src/hud.ts'
import {defaults,prefs} from '../src/ui.ts'

test('FPS counts completed render intervals and excludes paused time',()=>{
  const hud=Object.create(Hud.prototype)
  const label=hud.fps={hidden:true,textContent:''}
  const previous=prefs.fps
  try{
    assert.equal(defaults.fps,false)
    prefs.fps=true
    hud.resetFps()
    assert.equal(label.hidden,false)
    for(let i=0;i<60;i++)hud.frame(i*1000/60)
    assert.equal(label.textContent,'— FPS')
    hud.frame(1000)
    assert.equal(label.textContent,'60 FPS')
    for(let i=1;i<=10;i++)hud.frame(1000+i*110)
    assert.equal(label.textContent,'9 FPS')

    hud.frame(2150)
    hud.resetFps()
    for(let i=0;i<=20;i++)hud.frame(30000+i*50)
    assert.equal(label.textContent,'20 FPS')
    prefs.fps=false
    hud.resetFps()
    assert.equal(label.hidden,true)
    hud.frame(32000)
    hud.frame(33000)
    assert.equal(label.textContent,'— FPS')
  }finally{prefs.fps=previous}
})
