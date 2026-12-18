// 웹의 캔버스 그리기 함수를 Node에서 실행하고 명령을 JSON으로 출력한다.
//   node scripts/port/canvas.mjs <모듈>      scripts/port/canvas/<모듈>.mjs 의 그림 목록
// 결과: [{name,width,height,opaque,ops,canvases:[{width,height,opaque,ops}]}]
// 글자 폭은 canvas.js의 추정식, 화소 읽기는 0이다. Rust의 seoul-canvas `trace`가 같은 규칙을 쓴다.
import {makeCanvas,pathClass} from '../../native/metal/js/host/canvas.js'

const made=[]
const create=()=>{const c=makeCanvas();made.push(c);return c}
globalThis.Path2D=pathClass()
globalThis.document={documentElement:{lang:'ko'},createElement:name=>{
  if(name!=='canvas')throw Error('지원하지 않는 요소 '+name)
  return create()
}}

const drawings=[]
function record(name,canvas){
  const canvases=[],ids=new Map()
  const encode=v=>{
    if(v===null||typeof v!=='object')return Object.is(v,undefined)?null:v
    if(Array.isArray(v))return v.map(encode)
    if(v.pixels)return {pixels:{width:v.pixels.width,height:v.pixels.height,data:Array.from(v.pixels.data)}}
    if(v.getContext){
      if(!ids.has(v)){
        const entry={};ids.set(v,canvases.push(entry)-1);Object.assign(entry,body(v))
      }
      return {canvas:ids.get(v)}
    }
    if(ArrayBuffer.isView(v))return [...v]
    return v
  }
  const body=c=>({width:c.width,height:c.height,opaque:c.recorder?.options?.alpha===false,ops:(c.recorder?.log??[]).map(encode)})
  drawings.push({name,...body(canvas),canvases})
}
/** 한 장을 그린다. draw(ctx,w,h) */
export function draw(name,width,height,paint){
  const c=create();c.width=width;c.height=height
  paint(c.getContext('2d'),width,height)
  record(name,c)
}
/** 실행하는 동안 만들어진 캔버스를 순서대로 기록한다. 이름은 name.0, name.1, … */
export function capture(name,run){
  const from=made.length,value=run()
  made.slice(from).forEach((c,i)=>record(name+'.'+i,c))
  return value
}
if(process.argv[1]===new URL(import.meta.url).pathname){
  const {default:run}=await import('./canvas/'+process.argv[2]+'.mjs')
  await run({draw,capture})
  process.stdout.write(JSON.stringify(drawings))
}
