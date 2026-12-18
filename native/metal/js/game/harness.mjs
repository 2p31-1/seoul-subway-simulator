// Run the bundled game in an empty V8 context: no DOM, no Node globals, as in
// JavaScriptCore. Time only moves through run(), so results are repeatable.
import vm from 'node:vm'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {setImmediate as turn} from 'node:timers/promises'
import {build} from './build.mjs'

const files=new URL('../../../../public/',import.meta.url)
let script
const buffer=b=>b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)

export async function launch({query='',prefs={},date='2026-12-16T12:00:00+09:00',ground}={}){
  script??=new vm.Script(await build(),{filename:'game.js'})
  const log=[]
  let stored=JSON.stringify({'ts:prefs:v1':JSON.stringify(prefs)})
  const native={
    query,ground,wall:Date.parse(date),
    read(path){
      try{return buffer(readFileSync(new URL(path,files)))}catch{return null}
    },
    gunzip:data=>buffer(gunzipSync(new Uint8Array(data))),
    text:data=>new TextDecoder().decode(data),
    load:()=>stored,save(text){stored=text},
    log(level,text){log.push(level+': '+text)}
  }
  const context=vm.createContext({native})
  script.runInContext(context)
  const {game}=context
  let now=0
  const start=Date.parse(date)
  const step=async ms=>{
    now+=ms
    game.tick(now,start+now)
    await turn()
  }
  const app={
    game,context,log,step,evaluate:code=>vm.runInContext(code,context),
    get now(){return now},
    get stored(){return JSON.parse(stored)},
    get sim(){return game.current.sim},
    get world(){return game.current.world},
    state:()=>JSON.parse(game.state()),
    async run(seconds,until){
      for(let t=0;t<seconds;t+=1/60){
        await step(1000/60)
        if(until?.())return
      }
      if(until)throw Error('제한 시간 '+seconds+'초 초과')
    },
    $:selector=>context.document.querySelector(selector),
    text:selector=>app.$(selector)?.textContent,
    visible(selector){
      for(let el=app.$(selector);el;el=el.parentElement)if(el.hidden)return false
      return !!app.$(selector)
    },
    async key(code,bits){game.key(code,true,false,bits);await step(16);game.key(code,false,false,bits)},
    async hold(code,until,bits){
      game.key(code,true,false,bits)
      try{await app.run(6.5,until)}finally{game.key(code,false,false,bits)}
    },
    async click(selector){
      if(!game.click(selector))throw Error('요소 없음 '+selector)
      await step(16)
    },
    async start(mode='drive'){
      await app.click('#'+mode)
      await app.run(60,()=>game.current?.stage==='on')
    }
  }
  for(let i=0;i<400&&!app.$('#drive');i++)await step(5)
  if(!app.$('#drive'))throw Error('시작 화면 없음\n'+log.join('\n'))
  return app
}
