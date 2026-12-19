// 웹 모듈을 실행해 Rust 이식과 비교할 값을 낸다. 보통 Rust 시험(port/oracle.rs)이 부른다.
//   PORT_MATH_WASM=seoul_math.wasm node scripts/port/oracle.mjs scene/geometry > 결과
// cases/<이름>.mjs는 기본 내보내기로 {사례 이름: 입력과 출력을 돌려주는 함수}를 준다.
//   export default {curve: () => ({input: {seed: 3}, output: curve(3)})}
import fs from 'node:fs'
import path from 'node:path'
import {pathToFileURL,fileURLToPath} from 'node:url'
import {registerHooks} from 'node:module'
import {imageSize,shared} from '../../native/metal/js/host/node.mjs'
import {useChromeMath} from './chrome-math.mjs'

// 무엇이든 불러오기 전에 바꿔야 모듈 상단의 계산도 같아진다.
useChromeMath()
// CSS는 빈 모듈로 본다. 확장자 없는 경로는 .ts로 읽는다.
registerHooks({resolve(id,context,next){
  return next(/^\.\.?\/(.*\/)?[^./]+$/.test(id)&&context.parentURL?.endsWith('.ts')?id+'.ts':id,context)
},load(url,context,next){
  // 형식 표시 없는 JSON은 Vite처럼 모듈로 준다.
  if(url.endsWith('.json')&&!context.importAttributes?.type)
    return {format:'module',source:'export default '+fs.readFileSync(new URL(url),'utf8'),shortCircuit:true}
  return url.endsWith('.css')?{format:'module',source:'',shortCircuit:true}:next(url,context)
}})
const copy=b=>b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)
const zlib=await import('node:zlib')
globalThis.native={size:f=>imageSize(fs.readFileSync(shared+f)),text:b=>Buffer.from(b).toString('utf8'),utf8:s=>copy(Buffer.from(s)),
  read:f=>{try{return copy(fs.readFileSync(shared+f))}catch{return null}},gunzip:b=>copy(zlib.gunzipSync(Buffer.from(b))),
  now:()=>performance.now()}
// 앱 안의 장면 실행기가 쓰는 브라우저 대역을 그대로 쓴다. navigator는 Node에도 있어 먼저 치운다.
delete globalThis.fetch
const log=console.log;console.log=console.error
await import('../../native/metal/js/host/dom.js')
const {encode}=await import('./encode.mjs')
// PORT_CANVAS=1이면 사례들이 만든 캔버스의 명령을 '#canvases'에 함께 낸다(port/oracle.rs의 canvases).
const canvases=[]
if(process.env.PORT_CANVAS){
  const create=document.createElement
  document.createElement=name=>{const e=create(name);if(name==='canvas')canvases.push(e);return e}
}
const out=[]
for(const name of process.argv.slice(2)){
  const file=path.join(path.dirname(fileURLToPath(import.meta.url)),'cases',name+'.mjs')
  const cases=(await import(pathToFileURL(file))).default
  const list={}
  for(const key in cases)list[key]=await cases[key]()
  if(process.env.PORT_CANVAS){
    const {record}=await import('./canvas-record.mjs'),used=new Set()
    const drawn=canvases.splice(0).filter(c=>c.recorder?.log.length).map(c=>[c,record(c,used)])
    list['#canvases']=JSON.stringify(drawn.map(([c,r])=>({...r,source:used.has(c)})))
  }
  out.push(list)
}
process.stdout.write(encode(out.length===1?out[0]:out))
